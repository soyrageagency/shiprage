//! Temporary access to a client's server.
//!
//! No password ever reaches this program: the system `ssh` asks for it in the person's own terminal,
//! once, to add a key made only for this job. The server itself stops accepting that key when its time
//! is up, so an access nobody closes still ends. The key lives in `~/.shiprage/access/<client>/`, away
//! from the project, where it cannot be committed or shipped by mistake.
//!
//! When shiprage is installed on the server there is no key at all: commands run here, and `sudo` asks
//! the person for permission.

use std::fmt::Write as _;
use std::io::{IsTerminal, Write as _};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

use crate::client::Studio;

/// Adds the key. The date is worked out on the server because sshd reads it in the server's own time
/// zone, and only recent versions accept one in UTC. Arguments: public key, hours, comment.
const GRANT: &str = r#"set -eu
umask 077
unset TZ
at=$(( $(date +%s) + $2 * 3600 ))
when=$(date -d "@$at" +%Y%m%d%H%M%S 2>/dev/null || date -r "$at" +%Y%m%d%H%M%S)
case $when in *[!0-9]*) when= ;; esac
[ ${#when} -eq 14 ] || { echo 'shiprage: this server cannot work out the closing date' >&2; exit 1; }
mkdir -p "$HOME/.ssh"
f=$HOME/.ssh/authorized_keys
if [ -s "$f" ] && [ -n "$(tail -c 1 "$f")" ]; then echo >> "$f"; fi
printf '%s\n' "restrict,pty,expiry-time=\"$when\" $1 $3" >> "$f"
if command -v restorecon >/dev/null 2>&1; then restorecon -R "$HOME/.ssh" 2>/dev/null || :; fi
"#;

/// Prints the closing date and the time zone. Argument: comment.
const CONFIRM: &str = r#"unset TZ
sed -n "s/.*expiry-time=\"\([0-9]*\)\".* $1\$/\1/p" "$HOME/.ssh/authorized_keys"
date +%Z
"#;

/// Removes the line and leaves the rest of the file as it was. Argument: comment.
const REVOKE: &str = r#"set -eu
umask 077
f=$HOME/.ssh/authorized_keys
[ -f "$f" ] || exit 0
[ ! -L "$f" ] || f=$(readlink -f "$f")
t=$f.$1
cp -p "$f" "$t"
grep -v -- " $1\$" "$f" > "$t" || [ $? -eq 1 ]
mv -f "$t" "$f"
"#;

#[derive(Serialize, Deserialize)]
struct Access {
    client: String,
    /// Two studios may have a client with the same name and different servers.
    studio: PathBuf,
    /// Nothing when shiprage is on the server itself.
    remote: Option<Remote>,
    /// Seconds since 1970, on this computer's clock.
    expires: u64,
}

#[derive(Serialize, Deserialize)]
struct Remote {
    user: String,
    host: String,
    port: u16,
    /// Comment that tells our line apart in `authorized_keys`.
    id: String,
    /// Closing date as the server says it.
    until: String,
}

impl Access {
    fn target(&self) -> String {
        self.remote.as_ref().map_or("local".into(), |r| format!("{}@{} port {}", r.user, r.host, r.port))
    }

    fn log(&self, event: &str) -> Result<()> {
        let docs = self.studio.join(&self.client).join("docs");
        std::fs::create_dir_all(&docs)?;
        let path = docs.join("server-log.md");
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .with_context(|| format!("cannot write {}", path.display()))?;
        let mut line = String::new();
        if file.metadata()?.len() == 0 {
            line.push_str("# Server log\n\nEvery access to the client's server, in UTC. Newest last.\n\n");
        }
        let _ = writeln!(line, "- {} · {} · {event}", crate::utc_now(), self.target());
        Ok(file.write_all(line.as_bytes())?)
    }
}

pub struct Servers {
    /// One folder for each open access.
    base: PathBuf,
    studio: Studio,
}

impl Servers {
    pub fn new(studio: Studio) -> Result<Self> {
        Ok(Self { base: crate::home()?.join("access"), studio })
    }

    /// `target` is `user@host`, or `local` when shiprage is on the server. `identity` is the person's own
    /// key, when it is not one of those `ssh` finds alone.
    pub fn open(&self, client: &str, target: &str, port: u16, hours: u32, identity: Option<&Path>) -> Result<String> {
        guard(target == "local")?;
        if target == "local" {
            return self.grant_local(client, hours);
        }
        // Checked before asking for a terminal, so the command given to the person is a correct one.
        check_client(client)?;
        parse_target(target)?;
        if !std::io::stdin().is_terminal() {
            bail!(
                "opening an access is for a person: ssh may ask for a password. Run this in your own terminal:\n  \
                 shiprage server open {client} {target} --port {port} --hours {hours}"
            );
        }
        if cfg!(windows) && std::env::var_os("TERM_PROGRAM").is_some_and(|t| t == "mintty") {
            bail!("the Git Bash window cannot show ssh's questions. Run this in PowerShell or Windows Terminal");
        }
        self.grant(client, target, port, hours, identity)
    }

    fn grant_local(&self, client: &str, hours: u32) -> Result<String> {
        let expires = now() + seconds(hours)?;
        let home = self.prepare(client)?;
        let access = Access { client: client.into(), studio: self.root()?, remote: None, expires };
        self.save(&home, &access)?;
        access.log(&format!("open, {hours} h"))?;
        Ok(format!(
            "{client}: commands run on this computer for {hours} h, without a key.\nSteps that need root use sudo, and sudo asks you, in your terminal"
        ))
    }

    fn grant(&self, client: &str, target: &str, port: u16, hours: u32, identity: Option<&Path>) -> Result<String> {
        let (user, host) = parse_target(target)?;
        if port == 0 {
            bail!("0 is not a port");
        }
        // Counted from before the connection: this side never believes in more time than the server.
        let expires = now() + seconds(hours)?;
        let identity = identity.map(std::path::absolute).transpose()?;
        if let Some(file) = identity.as_ref().filter(|f| !f.is_file()) {
            bail!("no key in {}", file.display());
        }
        let home = self.prepare(client)?;
        let done = (|| {
            let key = make_key(&home)?;
            let mut remote = Remote { user, host, port, id: comment(&key)?, until: String::new() };
            eprintln!(
                "Adding a key for {hours} h to {target}. The questions that follow are ssh's own:\ncheck the server's \
                 fingerprint and type your password here. shiprage does not see it.\n"
            );
            let mut ssh = person(&home, &remote, identity.as_deref());
            let status = ssh.arg(script(GRANT, &[&key, &hours.to_string(), &remote.id])).status();
            if !status.context(NO_SSH)?.success() {
                bail!("the key was not added. See ssh's message above");
            }
            let check = ssh_with_key(&home, &remote, false)
                .arg(script(CONFIRM, &[&remote.id]))
                .stdin(Stdio::null())
                .stderr(Stdio::inherit())
                .output()?;
            remote.until = until(&String::from_utf8_lossy(&check.stdout)).filter(|_| check.status.success()).context(
                "the server took the key but does not accept it. It needs OpenSSH 7.7 or later and the usual \
                 authorized_keys file. The key has been deleted here, so what was added there is useless",
            )?;
            let access = Access { client: client.into(), studio: self.root()?, remote: Some(remote), expires };
            self.save(&home, &access)?;
            access.log(&format!("open, {hours} h, key {}", access.remote.as_ref().map_or("", |r| &r.id)))?;
            Ok(access)
        })();
        let access = match done {
            Ok(access) => access,
            Err(e) => {
                remove(&home)?;
                return Err(e);
            }
        };
        Ok(format!(
            "{client}: open to {} until {} on the server's clock.\nClose it when you finish: shiprage server close {client}",
            access.target(),
            access.remote.as_ref().map_or("", |r| &r.until)
        ))
    }

    /// Runs one command and returns its exit code. The arguments arrive as they were given: for pipes and
    /// variables use `sh -c '...'`.
    pub fn run(&self, client: &str, command: &[String]) -> Result<u8> {
        guard(false)?;
        let access = self.load(client)?;
        guard(access.remote.is_none())?;
        if access.studio != self.root()? {
            bail!("the open access for `{client}` belongs to {}, not to this folder", access.studio.display());
        }
        if access.expires <= now() {
            bail!("{}. Open it again if you still need it", self.expire(&access)?);
        }
        let Some((program, rest)) = command.split_first() else { bail!("say which command to run") };
        // Written first: a command that is interrupted has also touched the server.
        access.log(&format!("run `{}`", printable(&mask(command))))?;
        let status = match &access.remote {
            None => local(client, program, rest)?,
            Some(remote) => {
                let terminal = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
                ssh_with_key(&self.base.join(client), remote, terminal)
                    .arg(remote_command(command))
                    .status()
                    .context(NO_SSH)?
            }
        };
        if access.remote.is_some() && status.code() == Some(255) {
            eprintln!("shiprage: ssh could not finish the connection to {}", access.target());
        }
        Ok(status.code().and_then(|c| u8::try_from(c).ok()).unwrap_or(1))
    }

    /// What happened, and whether nothing usable is left on the server.
    pub fn close(&self, client: &str) -> Result<(String, bool)> {
        check_client(client)?;
        let home = self.base.join(client);
        if home.is_dir() && !home.join("access.json").is_file() {
            remove(&home)?;
            return Ok((format!("{client}: deleted a key that was never finished opening"), true));
        }
        let access = self.load(client)?;
        if access.expires <= now() {
            return Ok((self.expire(&access)?, true));
        }
        let gone = match &access.remote {
            None => true,
            Some(remote) => ssh_with_key(&home, remote, false)
                .arg(script(REVOKE, &[&remote.id]))
                .stdin(Stdio::null())
                .status()
                .is_ok_and(|s| s.success()),
        };
        // Whatever the server said, the key does not stay here.
        remove(&home)?;
        let text = match &access.remote {
            Some(r) if !gone => format!(
                "{client}: the key is deleted here, but its line could not be removed from {}.\nNobody has the key any more, \
                 and the server stops accepting it at {}.\nTo remove the line, delete the one that ends in {} from \
                 ~/.ssh/authorized_keys",
                access.target(),
                r.until,
                r.id
            ),
            Some(_) => format!("{client}: closed. The key is gone from {} and from this computer", access.target()),
            None => format!("{client}: closed"),
        };
        if let Err(e) = access.log(if gone { "close" } else { "close, line left on the server until it expires" }) {
            eprintln!("warning: {e:#}");
        }
        Ok((text, gone))
    }

    /// Clients whose server can be reached now. Night work does not start while there is one.
    pub fn reachable(&self) -> Vec<String> {
        let Ok(all) = std::fs::read_dir(&self.base) else { return Vec::new() };
        let names = all.filter_map(|e| Some(e.ok()?.file_name().to_string_lossy().into_owned()));
        names.filter(|n| self.load(n).is_ok_and(|a| a.expires > now())).collect()
    }

    pub fn list(&self) -> Result<String> {
        let mut rows = String::new();
        let mut notes = String::new();
        let mut folders: Vec<_> = match std::fs::read_dir(&self.base) {
            Ok(all) => all.filter_map(|e| Some(e.ok()?.file_name().to_string_lossy().into_owned())).collect(),
            Err(_) => Vec::new(),
        };
        folders.sort();
        for client in folders {
            if !self.base.join(&client).join("access.json").is_file() {
                let _ = writeln!(notes, "{client}: not finished opening. shiprage server close {client}");
                continue;
            }
            let access = self.load(&client)?;
            let left = access.expires.saturating_sub(now());
            if left == 0 {
                let _ = writeln!(notes, "{}", self.expire(&access)?);
            } else {
                let _ = writeln!(
                    rows,
                    "| {client} | {} | {} h {:02} min |",
                    access.target(),
                    left / 3600,
                    left % 3600 / 60
                );
            }
        }
        if rows.is_empty() {
            rows = "No open access\n".into();
        } else {
            rows.insert_str(0, "| Client | Server | Time left |\n|---|---|---|\n");
        }
        Ok(format!("{rows}{notes}").trim_end().into())
    }

    fn root(&self) -> Result<PathBuf> {
        let root = &self.studio.0;
        std::fs::canonicalize(root).with_context(|| format!("no clients folder in {}", root.display()))
    }

    /// An empty private folder for a new access.
    fn prepare(&self, client: &str) -> Result<PathBuf> {
        check_client(client)?;
        self.studio.get(client)?;
        let home = self.base.join(client);
        if home.join("access.json").is_file() {
            let access = self.load(client)?;
            if access.expires > now() {
                bail!(
                    "`{client}` already has an access open to {}. Close it first: shiprage server close {client}",
                    access.target()
                );
            }
            eprintln!("{}", self.expire(&access)?);
        } else if home.exists() {
            remove(&home)?;
        }
        private_folder(&self.base)?;
        private_folder(&home)?;
        Ok(home)
    }

    fn save(&self, home: &Path, access: &Access) -> Result<()> {
        Ok(std::fs::write(home.join("access.json"), serde_json::to_string_pretty(access)? + "\n")?)
    }

    fn load(&self, client: &str) -> Result<Access> {
        check_client(client)?;
        let file = self.base.join(client).join("access.json");
        let Ok(text) = std::fs::read_to_string(&file) else {
            bail!(
                "`{client}` has no open access. In your own terminal: shiprage server open {client} user@host \
                 (or `local` on the server itself)"
            );
        };
        serde_json::from_str(&text).with_context(|| format!("{} is damaged", file.display()))
    }

    fn expire(&self, access: &Access) -> Result<String> {
        remove(&self.base.join(&access.client))?;
        if let Err(e) = access.log("expired, key deleted") {
            eprintln!("warning: {e:#}");
        }
        Ok(match &access.remote {
            Some(r) => format!(
                "{}: the access expired and its key is deleted. The server stops accepting it at {}; the line that ends in {} \
                 may be left in ~/.ssh/authorized_keys",
                access.client, r.until, r.id
            ),
            None => format!("{}: the local access expired", access.client),
        })
    }
}

const NO_SSH: &str = "cannot start ssh. Install the OpenSSH client";

fn guard(local: bool) -> Result<()> {
    refuse(crate::night::working(), std::env::var_os("SHIPRAGE_CONTAINER").is_some(), local)
}

fn refuse(night: bool, container: bool, local: bool) -> Result<()> {
    if night {
        bail!("night work has no access to servers. A person has to be there");
    }
    if container && local {
        bail!(
            "shiprage is inside its container, which cannot control the server it runs on, and should not. Reach the \
             server by SSH instead: shiprage server open <client> user@host"
        );
    }
    Ok(())
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn seconds(hours: u32) -> Result<u64> {
    if !(1..=72).contains(&hours) {
        bail!("an access lasts from 1 to 72 hours");
    }
    Ok(u64::from(hours) * 3600)
}

/// The same names `shiprage client` gives to folders, so one can never point outside.
fn check_client(name: &str) -> Result<()> {
    let ok = !name.is_empty()
        && name.chars().count() <= 100
        && !name.starts_with('-')
        && name.chars().all(|c| c.is_alphanumeric() || c == '-');
    if !ok {
        bail!("{name:?} is not a client folder. See `shiprage client list`");
    }
    Ok(())
}

fn parse_target(target: &str) -> Result<(String, String)> {
    let Some((user, host)) = target.split_once('@') else { bail!("expected user@host or `local`, got {target:?}") };
    let word = |s: &str, extra: &str| {
        s.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
            && s.chars().all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
    };
    if user.len() > 32 || !word(user, "._-") {
        bail!("{user:?} is not a user name");
    }
    let bare = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(host);
    let name = host.len() <= 253
        && host.split('.').all(|l| l.len() <= 63 && !l.contains('_') && word(l, "-") && !l.ends_with('-'));
    if bare.parse::<IpAddr>().is_err() && !name {
        bail!("{host:?} is not a host name or an address. A port goes in --port");
    }
    Ok((user.into(), bare.into()))
}

fn private_folder(path: &Path) -> Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path).with_context(|| format!("cannot create {}", path.display()))?;
    #[cfg(unix)]
    std::fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    #[cfg(windows)]
    {
        // By number, because the name of an account changes with the language and the domain.
        let system = PathBuf::from(std::env::var_os("SystemRoot").context("no SystemRoot")?).join("System32");
        let who = Command::new(system.join("whoami.exe")).args(["/user", "/fo", "csv", "/nh"]).output()?;
        let who = String::from_utf8_lossy(&who.stdout);
        let sid = who.trim().trim_matches('"').rsplit('"').next().filter(|s| s.starts_with("S-1-"));
        let grant = format!("*{}:(OI)(CI)F", sid.context("cannot tell which Windows account this is")?);
        let done = Command::new(system.join("icacls.exe"))
            .arg(path)
            .args(["/inheritance:r", "/grant:r", &grant, "/q"])
            .output()?;
        if !done.status.success() {
            bail!("cannot make {} private: {}", path.display(), String::from_utf8_lossy(&done.stderr).trim());
        }
    }
    Ok(())
}

fn remove(home: &Path) -> Result<()> {
    std::fs::remove_dir_all(home).with_context(|| format!("cannot delete {}. Delete it by hand", home.display()))
}

/// The system's OpenSSH. On Windows the one that comes with it goes before others in PATH, which read
/// quotes in their own way.
fn openssh(name: &str) -> Command {
    let own = std::env::var_os("SystemRoot")
        .map(|r| PathBuf::from(r).join("System32").join("OpenSSH").join(format!("{name}.exe")))
        .filter(|p| cfg!(windows) && p.is_file());
    Command::new(own.unwrap_or_else(|| name.into()))
}

/// Writes `key` and returns the public half, without the comment.
fn make_key(home: &Path) -> Result<String> {
    let done = openssh("ssh-keygen")
        .current_dir(home)
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "shiprage", "-f", "key"])
        .stdin(Stdio::null())
        .output()
        .context("cannot start ssh-keygen. Install the OpenSSH client")?;
    if !done.status.success() {
        bail!("ssh-keygen: {}", String::from_utf8_lossy(&done.stderr).trim());
    }
    let public = std::fs::read_to_string(home.join("key.pub"))?;
    let mut words = public.split_whitespace();
    match (words.next(), words.next()) {
        (Some("ssh-ed25519"), Some(data)) => Ok(format!("ssh-ed25519 {data}")),
        _ => bail!("ssh-keygen wrote something that is not an ed25519 key"),
    }
}

/// Unique because the key is: the end of the key itself.
fn comment(key: &str) -> Result<String> {
    let data = STANDARD.decode(key.rsplit(' ').next().unwrap_or_default())?;
    let end = data.get(data.len().saturating_sub(8)..).unwrap_or_default();
    Ok(end.iter().fold(String::from("shiprage-"), |mut o, b| {
        let _ = write!(o, "{b:02x}");
        o
    }))
}

/// Runs inside the access folder, so the paths are plain names that no version of ssh can misread. The
/// person's configuration is left out: an alias or a relaxed check there would change what this does.
fn ssh(home: &Path, remote: &Remote) -> Command {
    let mut ssh = openssh("ssh");
    ssh.current_dir(home).args(["-F", "none", "-l", &remote.user, "-p", &remote.port.to_string()]);
    for option in [
        "UserKnownHostsFile=known_hosts",
        "GlobalKnownHostsFile=known_hosts",
        "UpdateHostKeys=no",
        "CheckHostIP=no",
        "ConnectTimeout=20",
        "ServerAliveInterval=30",
    ] {
        ssh.args(["-o", option]);
    }
    ssh
}

/// The first connection, with the person's own password or key.
fn person(home: &Path, remote: &Remote, identity: Option<&Path>) -> Command {
    let mut ssh = ssh(home, remote);
    ssh.args(["-T", "-o", "StrictHostKeyChecking=ask"]);
    if let Some(file) = identity {
        ssh.args(["-o", "IdentitiesOnly=yes", "-i"]).arg(file);
    }
    ssh.args(["--", &remote.host]);
    ssh
}

/// Every other connection. It asks nothing and only knows the server accepted at the start.
fn ssh_with_key(home: &Path, remote: &Remote, terminal: bool) -> Command {
    let mut ssh = ssh(home, remote);
    ssh.args([if terminal { "-t" } else { "-T" }, "-i", "key"]);
    for option in ["IdentitiesOnly=yes", "IdentityAgent=none", "BatchMode=yes", "StrictHostKeyChecking=yes"] {
        ssh.args(["-o", option]);
    }
    ssh.args(["--", &remote.host]);
    ssh
}

/// ssh sends one line of text to the shell on the other side, so every argument is quoted. The word in
/// front also keeps the line from looking like an option.
fn remote_command(command: &[String]) -> String {
    command.iter().fold(String::from("exec"), |o, arg| o + " " + &quote(arg))
}

fn script(text: &str, args: &[&str]) -> String {
    let words: Vec<String> = ["sh", "-c", text, "shiprage"].iter().chain(args).map(|s| s.to_string()).collect();
    remote_command(&words)
}

fn quote(arg: &str) -> String {
    format!("'{}'", arg.replace('\'', r"'\''"))
}

/// Reads what `CONFIRM` prints.
fn until(output: &str) -> Option<String> {
    let mut lines = output.lines().map(str::trim);
    let d = lines.next().filter(|d| d.len() == 14 && d.bytes().all(|b| b.is_ascii_digit()))?;
    let zone: String = lines.next()?.chars().filter(|c| c.is_ascii_alphanumeric() || "+-".contains(*c)).collect();
    let date = format!("{}-{}-{} {}:{}:{} {zone}", &d[..4], &d[4..6], &d[6..8], &d[8..10], &d[10..12], &d[12..]);
    Some(date.trim_end().into())
}

fn local(client: &str, program: &str, rest: &[String]) -> Result<ExitStatus> {
    let mut command = Command::new(program);
    if program == "sudo" {
        // Never lets sudo ask in the middle of a step: permission is given before, by a person.
        command.arg("-n");
        let granted = || Command::new("sudo").args(["-n", "true"]).stdin(Stdio::null()).stderr(Stdio::null()).status();
        if !granted().context("cannot start sudo")?.success() {
            let person = std::io::stdin().is_terminal() && Command::new("sudo").arg("-v").status()?.success();
            if !person {
                bail!(
                    "this step needs root, and sudo gives permission to one terminal only. Run it in yours, where sudo can ask \
                     you:\n  shiprage server run {client} -- sudo ..."
                );
            }
        }
    }
    command.args(rest).status().with_context(|| format!("cannot start {program}"))
}

/// One line of a Markdown document, whatever the command contains.
fn printable(text: &str) -> String {
    let line: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let line = line.split_whitespace().collect::<Vec<_>>().join(" ").replace('`', "'");
    if line.chars().count() <= 500 { line } else { line.chars().take(499).chain(['…']).collect() }
}

const HIDDEN: &str = "***";

/// The command as it goes in the log. When in doubt it hides too much: the log is kept, sent and read by
/// others. A password with nothing around it that says so cannot be recognised.
fn mask(command: &[String]) -> String {
    let all = command.join(" ");
    let lower = all.to_lowercase();
    let sure = ["chpasswd", "password-stdin", "htpasswd", "openssl passwd", "sudo -s", "identified by", " password '"];
    if sure.iter().any(|s| lower.contains(s)) || all.contains("PRIVATE KEY") {
        return format!("{} {HIDDEN}", command.first().map_or("", |c| c.split_whitespace().next().unwrap_or("")));
    }
    // Short options that carry a password only in some programs.
    let short: Vec<&str> = [
        ("sshpass", "-p"),
        ("docker", "-p"),
        ("podman", "-p"),
        ("helm", "-p"),
        ("psql", "-W"),
        ("mysql", "-p"),
        ("mariadb", "-p"),
        ("redis-cli", "-a"),
        ("curl", "-u"),
        ("openssl", "-k"),
        ("ldap", "-w"),
    ]
    .iter()
    .filter(|(tool, _)| lower.contains(tool))
    .map(|(_, option)| *option)
    .collect();
    let mut next = false;
    let plain = |c: char| c.is_alphanumeric() || "-_=+:,./@%*".contains(c);
    let words = command.iter().map(|arg| {
        let seen = if next {
            // One argument is one value, whatever spaces it has.
            if arg.contains(char::is_whitespace) {
                next = false;
                HIDDEN.into()
            } else {
                word(arg, &short, &mut next)
            }
        } else {
            text(arg, &short, &mut next)
        };
        if !seen.is_empty() && seen.chars().all(plain) { seen } else { quote(&seen) }
    });
    words.collect::<Vec<_>>().join(" ")
}

/// Masks each word of a piece of shell. A quoted string counts as part of its word.
fn text(source: &str, short: &[&str], next: &mut bool) -> String {
    let mut out = String::new();
    let mut current = String::new();
    let mut open = None;
    for c in source.chars() {
        match open {
            Some(q) => {
                current.push(c);
                if c == q {
                    open = None;
                }
            }
            None if c.is_whitespace() || ";|&()<>".contains(c) => {
                if !current.is_empty() {
                    out.push_str(&word(&std::mem::take(&mut current), short, next));
                }
                out.push(c);
            }
            None => {
                if c == '"' || c == '\'' {
                    open = Some(c);
                }
                current.push(c);
            }
        }
    }
    if !current.is_empty() {
        out.push_str(&word(&current, short, next));
    }
    out
}

fn word(source: &str, short: &[&str], next: &mut bool) -> String {
    if std::mem::take(next) {
        // `Authorization: Bearer <token>`: the secret is one word further.
        if ["bearer", "basic", "token"].contains(&source.to_lowercase().as_str()) {
            *next = true;
            return source.into();
        }
        // What is hidden here may be an option with a secret of its own after it.
        if source.starts_with('-') {
            word(source, short, next);
        }
        return HIDDEN.into();
    }
    for q in ['"', '\''] {
        if let Some(inner) = source.strip_prefix(q).and_then(|s| s.strip_suffix(q)).filter(|s| !s.contains(q)) {
            return format!("{q}{}{q}", text(inner, short, next));
        }
    }
    // `-su value` may be several options with the secret after them, and `-psecretu` one with it inside: when
    // it can be both, both are hidden.
    let letters = source.strip_prefix('-').filter(|l| l.len() > 1 && l.chars().all(char::is_alphabetic));
    let joined = letters.is_some_and(|l| short.iter().any(|o| l.ends_with(&o[1..])));
    if let Some(option) = short.iter().find(|o| source.starts_with(**o)) {
        let alone = source.len() == option.len();
        *next = alone || joined;
        return if alone { source.into() } else { format!("{option}{HIDDEN}") };
    }
    if joined {
        *next = true;
        return source.into();
    }
    let mut source = source.to_string();
    if let Some((scheme, rest)) = source.split_once("://") {
        if let Some((_, host)) = rest.rsplit_once('@') {
            source = format!("{scheme}://{HIDDEN}@{host}");
        }
    }
    let name = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    for (at, _) in source.match_indices(['=', ':']) {
        let before = source[..at].trim_end_matches(['"', '\'']);
        let start = before.char_indices().rev().take_while(|(_, c)| name(*c)).last().map_or(before.len(), |(i, _)| i);
        if names_a_secret(&before[start..]) {
            *next = source[at + 1..].is_empty();
            return if *next { source } else { format!("{}{HIDDEN}", &source[..=at]) };
        }
    }
    let user = ["--user", "--proxy-user"];
    if let Some((option, _)) = source.split_once('=').filter(|(o, v)| user.contains(o) && v.contains(':')) {
        return format!("{option}={HIDDEN}");
    }
    if source.starts_with('-') && (names_a_secret(&source) || (!short.is_empty() && user.contains(&source.as_str()))) {
        *next = true;
        return source;
    }
    let mut out = String::new();
    for part in source.split_inclusive(|c: char| !(name(c) || c == '+')) {
        let body = part.trim_end_matches(|c: char| !(name(c) || c == '+'));
        out.push_str(if random(body) { HIDDEN } else { body });
        out.push_str(&part[body.len()..]);
    }
    out
}

fn names_a_secret(name: &str) -> bool {
    let name = name.to_lowercase();
    ["pass", "pwd", "secret", "token", "key", "auth", "cred", "private", "cookie", "webhook"]
        .iter()
        .any(|w| name.contains(w))
}

/// Tokens of known services, long hexadecimal numbers and long mixtures of letters and digits.
fn random(s: &str) -> bool {
    let known = [
        "sk-",
        "sk_",
        "rk_",
        "pk_",
        "ghp_",
        "gho_",
        "ghs_",
        "github_pat_",
        "glpat-",
        "xox",
        "AKIA",
        "eyJ",
        "re_",
        "whsec_",
    ];
    let has = |f: fn(&char) -> bool| s.chars().any(|c| f(&c));
    (s.len() >= 12 && known.iter().any(|k| s.starts_with(k)))
        || (s.len() >= 32 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        || (s.len() >= 20
            && has(char::is_ascii_uppercase)
            && has(char::is_ascii_lowercase)
            && has(char::is_ascii_digit))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A studio with the client `lola` and a base folder that is not the real one.
    fn servers(name: &str) -> (Servers, PathBuf) {
        let root = std::env::temp_dir().join(format!("shiprage-test-server-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let studio = Studio(root.join("clients"));
        studio.create("Lola", "es").unwrap();
        (Servers { base: root.join("access"), studio }, root)
    }

    fn words(s: &str) -> Vec<String> {
        s.split(' ').map(Into::into).collect()
    }

    /// Runs a line as the shell of a server would, with its own home. `None` where there is no `sh`.
    fn shell(home: &Path, line: &str) -> Option<std::process::Output> {
        let done = Command::new("sh").args(["-c", line]).env("HOME", home).stdin(Stdio::null()).output();
        if done.is_err() && cfg!(windows) {
            eprintln!("skipped: no sh in PATH");
            return None;
        }
        Some(done.unwrap())
    }

    #[test]
    fn nothing_strange_reaches_ssh() {
        assert_eq!(parse_target("root@example.com").unwrap(), ("root".into(), "example.com".into()));
        assert_eq!(parse_target("deploy@203.0.113.7").unwrap().1, "203.0.113.7");
        assert_eq!(parse_target("deploy@[2001:db8::1]").unwrap().1, "2001:db8::1");
        for bad in [
            "example.com",
            "@example.com",
            "root@",
            "root@-oProxyCommand=calc",
            "-oProxyCommand=calc@example.com",
            "root@example.com -v",
            "root@example.com;id",
            "root@$(id)",
            "ro ot@example.com",
            "root'@example.com",
            "root@example.com:2222",
            "root@a@b",
            "root@a..b",
            "root@a-.com",
            "root@example.com\n",
            "root@fe80::1%eth0",
        ] {
            assert!(parse_target(bad).is_err(), "{bad:?}");
        }
        assert!(check_client("peluqueria-nunez-hijos").is_ok());
        for bad in ["", "..", ".", "a/b", r"a\b", "-rf", "a b", "a;b", "C:"] {
            assert!(check_client(bad).is_err(), "{bad:?}");
        }
        assert!(seconds(0).is_err() && seconds(73).is_err());
        assert_eq!(seconds(72).unwrap(), 259_200);
    }

    #[test]
    fn night_and_container_are_kept_out() {
        assert!(refuse(false, false, true).is_ok());
        assert!(refuse(false, true, false).is_ok());
        assert!(refuse(true, false, false).unwrap_err().to_string().contains("night"));
        assert!(refuse(false, true, true).unwrap_err().to_string().contains("container"));
    }

    #[test]
    fn arguments_cross_the_remote_shell_untouched() {
        let args = ["printf", "%s\n", "a b", "it's", "$(id) `id` $HOME", "; exit 9", "*", "", "--", "\"q\" \\ é"];
        let command: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let Some(done) = shell(&std::env::temp_dir(), &remote_command(&command)) else { return };
        assert_eq!(String::from_utf8(done.stdout).unwrap().trim_end_matches('\n'), args[2..].join("\n"));
    }

    #[test]
    fn the_line_is_added_dated_and_removed_alone() {
        let home = std::env::temp_dir().join(format!("shiprage-test-server-home-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        let file = home.join(".ssh/authorized_keys");
        let key = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g";
        let id = comment(key).unwrap();
        assert_eq!(id, "shiprage-191a1b1c1d1e1f20");

        // A server with no keys yet.
        let Some(done) = shell(&home, &script(GRANT, &[key, "8", &id])) else { return };
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        let line = std::fs::read_to_string(&file).unwrap();
        let date = line.strip_prefix("restrict,pty,expiry-time=\"").unwrap().split('"').next().unwrap();
        assert!(date.len() == 14 && date.bytes().all(|b| b.is_ascii_digit()), "{line}");
        assert_eq!(line, format!("restrict,pty,expiry-time=\"{date}\" {key} {id}\n"));

        // The same date in seconds is eight hours from now, in the machine's own zone.
        let (day, time) = date.split_at(8);
        let ask = format!("unset TZ; date -d '{day} {}:{}:{}' +%s", &time[..2], &time[2..4], &time[4..]);
        let at = String::from_utf8(shell(&home, &ask).unwrap().stdout).unwrap();
        if let Ok(at) = at.trim().parse::<u64>() {
            assert!(at.abs_diff(now() + 8 * 3600) < 120, "{date}");
        }
        let said = shell(&home, &script(CONFIRM, &[&id])).unwrap();
        let said = until(&String::from_utf8_lossy(&said.stdout)).unwrap();
        assert!(said.starts_with(&format!("{}-{}-{} ", &date[..4], &date[4..6], &date[6..8])), "{said}");
        assert!(until("nothing\nUTC").is_none());

        // Removing it empties the file, and keeps the lines of others, even without a last newline.
        assert!(shell(&home, &script(REVOKE, &[&id])).unwrap().status.success());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "");
        let others = format!("# mine\nssh-ed25519 AAAA marta@laptop\nssh-ed25519 BBBB {id}-other");
        std::fs::write(&file, &others).unwrap();
        assert!(shell(&home, &script(GRANT, &[key, "1", &id])).unwrap().status.success());
        assert_eq!(std::fs::read_to_string(&file).unwrap().lines().count(), 4);
        assert!(shell(&home, &script(REVOKE, &[&id])).unwrap().status.success());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), others + "\n");
        assert_eq!(std::fs::read_dir(home.join(".ssh")).unwrap().count(), 1, "no copies left behind");
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn a_connection_only_uses_its_own_files() {
        let remote = Remote {
            user: "root".into(),
            host: "example.com".into(),
            port: 2222,
            id: "shiprage-1".into(),
            until: String::new(),
        };
        let args = |c: Command| c.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ");
        let run = args(ssh_with_key(Path::new("."), &remote, false));
        for part in [
            "-F none -l root -p 2222",
            "UserKnownHostsFile=known_hosts",
            "-T -i key",
            "IdentitiesOnly=yes",
            "BatchMode=yes",
            "StrictHostKeyChecking=yes",
        ] {
            assert!(run.contains(part), "{part} in {run}");
        }
        assert!(run.ends_with("-- example.com"));
        let first = args(person(Path::new("."), &remote, None));
        assert!(first.contains("StrictHostKeyChecking=ask") && !first.contains("BatchMode"));
    }

    #[test]
    fn keys_are_new_and_private() {
        let (s, root) = servers("key");
        let home = s.prepare("lola").unwrap();
        let key = match make_key(&home) {
            Err(e) if e.to_string().contains("cannot start") => return eprintln!("skipped: {e}"),
            key => key.unwrap(),
        };
        assert!(comment(&key).unwrap().len() == 25 && home.join("key").is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&home).unwrap().permissions().mode() & 0o777, 0o700);
            assert_eq!(std::fs::metadata(home.join("key")).unwrap().permissions().mode() & 0o777, 0o600);
        }
        #[cfg(windows)]
        {
            let who = |path: &Path| {
                let list = Command::new("icacls").arg(path).output().unwrap();
                String::from_utf8_lossy(&list.stdout).matches(":(").count()
            };
            assert_eq!(who(&home), 1, "only its owner");
            // ssh-keygen also lets in the system and its administrators, as ssh allows.
            assert!(who(&home.join("key")) <= 3);
        }
        // An opening that was cut short does not block the next one, and `close` cleans it.
        s.prepare("lola").unwrap();
        assert!(!home.join("key").exists());
        assert!(s.list().unwrap().contains("not finished"));
        assert!(s.close("lola").unwrap().1);
        assert!(!home.exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn local_access_runs_logs_and_closes() {
        let (s, root) = servers("local");
        assert!(s.run("lola", &words("rustc --version")).is_err(), "nothing open");
        assert!(s.grant_local("nobody", 8).is_err());
        assert!(s.grant_local("lola", 73).is_err());
        s.grant_local("lola", 8).unwrap();
        assert!(s.grant_local("lola", 8).is_err(), "already open");
        assert_eq!(s.run("lola", &words("rustc --version")).unwrap(), 0);
        assert_ne!(s.run("lola", &words("rustc --password=hunter2")).unwrap(), 0);
        assert!(s.list().unwrap().contains("| lola | local | "), "{}", s.list().unwrap());
        assert!(s.close("lola").unwrap().1);
        assert_eq!(s.list().unwrap(), "No open access");
        let log = std::fs::read_to_string(root.join("clients/lola/docs/server-log.md")).unwrap();
        assert!(log.contains("local · open, 8 h") && log.contains("run `rustc --password=***`"), "{log}");
        assert!(log.trim_end().ends_with("local · close") && !log.contains("hunter2"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_expired_access_is_deleted_and_refused() {
        let (s, root) = servers("expired");
        let remote = || Remote {
            user: "root".into(),
            host: "server.invalid".into(),
            port: 22,
            id: "shiprage-1".into(),
            until: "2026-05-03 18:00:00 CEST".into(),
        };
        let put = |expires, studio| {
            let home = s.prepare("lola").unwrap();
            std::fs::write(home.join("key"), "secret").unwrap();
            s.save(&home, &Access { client: "lola".into(), studio, remote: Some(remote()), expires }).unwrap();
            home
        };
        let home = put(now() - 1, s.root().unwrap());
        let why = s.run("lola", &words("true")).unwrap_err().to_string();
        assert!(why.contains("expired") && !home.exists(), "{why}");

        // The same client name in another studio is another server.
        let home = put(now() + 600, root.clone());
        assert!(s.run("lola", &words("true")).unwrap_err().to_string().contains("belongs to"));
        std::fs::remove_dir_all(home).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_log_hides_secrets() {
        for (command, seen) in [
            ("docker compose up -d --build", "docker compose up -d --build"),
            ("mkdir -p /srv/lola/next", "mkdir -p /srv/lola/next"),
            ("env POSTGRES_PASSWORD=hunter2 ls", "env POSTGRES_PASSWORD=*** ls"),
            ("tool --password hunter2 x", "tool --password *** x"),
            ("tool --api-token=abc", "tool --api-token=***"),
            ("mysqldump -uroot -phunter2 shop", "mysqldump -uroot -p*** shop"),
            ("curl -u me:hunter2 https://a.b", "curl -u *** https://a.b"),
            ("psql postgres://me:hunter2@db:5432/x", "psql postgres://***@db:5432/x"),
            ("curl https://a.b/?token=abc", "curl 'https://a.b/?token=***'"),
            ("deploy ghp_abcdefghijklmnop", "deploy ***"),
            ("echo 0123456789abcdef0123456789abcdef", "echo ***"),
            ("echo Zm9vYmFyMTIzNDU2Nzg5MGFi", "echo ***"),
            ("htpasswd -b file me hunter2", "htpasswd ***"),
            ("docker login -u me -p hunter2 a.b", "docker login -u me -p *** a.b"),
            ("helm registry login --username me -p hunter2", "helm registry login --username me -p ***"),
            ("curl --user me:hunter2 a.b", "curl --user *** a.b"),
            ("curl --proxy-user=me:hunter2 a.b", "curl --proxy-user=*** a.b"),
            ("curl -su me:hunter2 a.b", "curl -su *** a.b"),
            ("mysql -psecretp shop", "mysql -p*** ***"),
            ("mysqldump -psecretp --password hunter2 shop", "mysqldump -p*** *** *** shop"),
            ("openssl version; curl -ku me:hunter2 a.b", "openssl 'version;' curl -k*** *** a.b"),
        ] {
            assert_eq!(mask(&words(command)), seen);
        }
        for inner in [
            "PASSWORD='hunter2 two' && ./go",
            "export SECRET=\"hunter2\"; ./go",
            "curl -H 'Authorization: Bearer hunter2' a.b",
            "curl -d '{\"password\": \"hunter2 two\"}' a.b",
            "echo hunter2 | docker login --password-stdin",
            "echo root:hunter2|chpasswd",
            "psql -c \"ALTER ROLE a PASSWORD 'hunter2'\"",
        ] {
            let seen = mask(&["sh".into(), "-c".into(), inner.into()]);
            assert!(!seen.contains("hunter2") && !seen.contains("two") && seen.contains(HIDDEN), "{seen}");
        }
        let long = ["tool", "--password", "hunter2 two words"].map(String::from);
        assert_eq!(mask(&long), "tool --password ***");
        assert_eq!(printable("a\n`b`\t c"), "a 'b' c");
        assert!(printable(&"é ".repeat(900)).chars().count() <= 500);
    }

    /// Against a throwaway sshd: SHIPRAGE_TEST_SSH="user@127.0.0.1 2222 /path/to/a/test/key".
    #[test]
    #[ignore = "needs a test ssh server"]
    fn opens_runs_and_closes_for_real() {
        let setting = std::env::var("SHIPRAGE_TEST_SSH").unwrap();
        let part: Vec<&str> = setting.splitn(3, ' ').collect();
        let (s, root) = servers("real");
        println!("{}", s.grant("lola", part[0], part[1].parse().unwrap(), 1, Some(Path::new(part[2]))).unwrap());
        assert_eq!(s.run("lola", &["sh".into(), "-c".into(), "exit 7".into()]).unwrap(), 7);
        assert_eq!(s.run("lola", &["test".into(), "a 'b' \"c\"".into(), "=".into(), "a 'b' \"c\"".into()]).unwrap(), 0);
        println!("{}", s.list().unwrap());
        let (text, gone) = s.close("lola").unwrap();
        println!("{text}");
        assert!(gone && s.list().unwrap() == "No open access");
        std::fs::remove_dir_all(&root).unwrap();
    }
}
