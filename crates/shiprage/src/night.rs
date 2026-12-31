//! Works through the clients while nobody is watching. One Claude Code or Codex session per client, a few
//! at a time, each with a log; in the morning there is one page to read.
//!
//! It only does work a person has already decided: a demo once the interview is closed, the real
//! site once the client has approved the demo. It never approves, sends or publishes.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

use crate::agent::Agent;
use crate::client::{Client, Stage, Studio};
use crate::interview::open_questions;

pub struct Options {
    pub agent: Agent,
    pub jobs: usize,
    /// Stop a session that takes longer than this.
    pub limit: Duration,
    pub permission_mode: String,
    /// Codex only: let the session use the network.
    pub network: bool,
    pub plugin: Option<PathBuf>,
    /// Only these clients. Empty: all of them.
    pub only: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub enum Task {
    Demo,
    Site,
    /// Nothing an agent may do alone, and why.
    Wait(String),
}

pub fn task(studio: &Studio, c: &Client) -> Task {
    let interview = std::fs::read_to_string(studio.0.join(&c.slug).join("docs/interview.md")).ok();
    match (c.stage, open_questions(interview.as_deref()), &c.demo_approved) {
        (_, None, _) => Task::Wait("no interview yet".into()),
        (Stage::Interview, Some(n), _) if n > 0 => Task::Wait(format!("{n} questions open in docs/interview.md")),
        (Stage::Interview | Stage::Direction, ..) => Task::Demo,
        (Stage::Demo, _, None) => Task::Wait("the client has not answered the demo".into()),
        (Stage::Demo, _, Some(_)) => Task::Site,
        (Stage::Build, ..) => Task::Site,
        (Stage::Launch | Stage::Live, ..) => Task::Wait("the next step needs you".into()),
    }
}

fn prompt(c: &Client, task: &Task) -> String {
    let job = match task {
        Task::Site => {
            "The client approved the demo. Move it to stage build if it is not there, and build the real site in site/ \
                       with every page in the blueprint, PROJECT.md and the console signature."
        }
        _ => {
            "Build the demo in demo/: the opening and one or two complete sections, working and labelled as a demo. If no \
              direction is chosen, choose the one that fits the interview best and write why in docs/direction.md. When it \
              passes review, move the client to stage demo."
        }
    };
    format!(
        "Work on the shiprage client `{slug}` (clients/{slug}, port {port}) as the client-builder agent of the shiprage plugin \
         describes. {job}\n\nNobody can answer questions now. Where a fact is missing write a [CLIENT: ...] marker and add it to \
         docs/questions-for-client.md. Work only inside clients/{slug}. Do not approve anything, contact anyone, publish or push. \
         Review the result as the design-reviewer agent describes and fix what it finds, twice. Save what is unfinished with \
         `shiprage client note`. Finish with a report of at most ten lines: what exists, where, what you could not check.",
        slug = c.slug,
        port = c.port
    )
}

pub fn plan(studio: &Studio, only: &[String]) -> Result<Vec<(Client, Task)>> {
    for slug in only {
        studio.get(slug)?;
    }
    let clients = studio.list()?.into_iter().filter(|c| only.is_empty() || only.contains(&c.slug));
    Ok(clients.map(|c| (c.clone(), task(studio, &c))).collect())
}

struct Running {
    client: Client,
    session: Session,
    started: Instant,
    log: PathBuf,
}

/// A file that says night work is going on. The variable of the session can be removed by the session; this is
/// looked at as well, and it is outside the folder the session works in.
struct Watch(PathBuf);

impl Watch {
    fn start() -> Result<Self> {
        let home = crate::home()?;
        std::fs::create_dir_all(&home)?;
        let watch = Self(home.join(format!("night-{}", std::process::id())));
        watch.beat()?;
        Ok(watch)
    }

    fn beat(&self) -> Result<()> {
        Ok(std::fs::write(&self.0, crate::utc_now())?)
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Is night work going on? Then nobody is there to approve, launch or open a server. A file that has not been
/// written for two minutes was left by a computer that went off.
pub fn working() -> bool {
    // Not knowing counts as night.
    std::env::var_os("SHIPRAGE_NIGHT").is_some() || crate::home().map_or(true, |home| marked(&home))
}

fn marked(home: &Path) -> bool {
    let files = match std::fs::read_dir(home) {
        Ok(files) => files,
        Err(e) => return e.kind() != std::io::ErrorKind::NotFound,
    };
    files.flatten().filter(|f| f.file_name().to_string_lossy().starts_with("night-")).any(|f| {
        let written = f.metadata().and_then(|m| m.modified());
        written.map_or(true, |t| t.elapsed().unwrap_or_default() < Duration::from_secs(120))
    })
}

/// A session and everything it starts. None of it outlives the run that watches it.
struct Session {
    child: Child,
    /// Windows ends what is in the job when this closes, even if this program is killed.
    #[cfg(windows)]
    _job: std::os::windows::io::OwnedHandle,
}

impl Session {
    #[cfg(unix)]
    fn start(command: &mut Command) -> std::io::Result<Self> {
        use std::os::unix::process::CommandExt;
        // A group of its own, so that it can be ended whole.
        Ok(Self { child: command.process_group(0).spawn()? })
    }

    #[cfg(windows)]
    fn start(command: &mut Command) -> std::io::Result<Self> {
        let job = job()?;
        let mut child = command.spawn()?;
        if let Err(e) = join(&job, &child) {
            let _ = child.kill();
            return Err(e);
        }
        Ok(Self { child, _job: job })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // The group can have members left after the session itself has finished.
        #[cfg(unix)]
        let _ = Command::new("kill")
            .args(["-KILL", "--", &format!("-{}", self.child.id())])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(windows)]
fn job() -> std::io::Result<std::os::windows::io::OwnedHandle> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::JobObjects::{
        CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectExtendedLimitInformation, SetInformationJobObject,
    };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: both pointers may be null, and the handle is checked before anything owns it.
    let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if raw.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: the handle is new and nobody else closes it.
    let job = unsafe { OwnedHandle::from_raw_handle(raw) };
    // SAFETY: `limits` is the structure this class asks for, and the size is its own.
    let done = unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of_val(&limits) as u32,
        )
    };
    if done == 0 { Err(std::io::Error::last_os_error()) } else { Ok(job) }
}

#[cfg(windows)]
fn join(job: &std::os::windows::io::OwnedHandle, child: &Child) -> std::io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    // SAFETY: both handles are open for as long as the references live.
    let done = unsafe {
        windows_sys::Win32::System::JobObjects::AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle())
    };
    if done == 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
}

/// Becomes true when the computer, the container or a person asks this program to stop. On Windows the job
/// takes care of it.
fn stop_asked() -> Result<Arc<AtomicBool>> {
    let flag = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    for signal in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM, signal_hook::consts::SIGHUP] {
        signal_hook::flag::register(signal, flag.clone())?;
    }
    Ok(flag)
}

pub fn run(studio: &Studio, opt: &Options, mut say: impl FnMut(&str)) -> Result<PathBuf> {
    let open = crate::server::Servers::new(Studio(studio.0.clone()))?.reachable();
    if !open.is_empty() {
        bail!(
            "a server is still open ({}). Close it before night work: shiprage server close <client>",
            open.join(", ")
        );
    }
    let stop = stop_asked()?;
    // Before the sessions, so that it is removed after they have ended.
    let watch = Watch::start()?;
    // As they were when the person left.
    let before = studio.list()?;
    let mut report = format!("# Night of {}\n", crate::today());
    // It returns with every session ended, also when something fails.
    let done = work(studio, opt, &watch, &stop, &mut report, &mut say);
    report.push_str(&settle(studio, &before));
    if let Err(e) = &done {
        let _ = write!(report, "\nThe night ended early: {e:#}\n");
    }
    report.push_str("\nNothing was sent, approved or published. Look at each demo before the client does.\n");
    let file = studio.0.join("morning.md");
    crate::client::replace(&file, &report)?;
    done.map(|()| file)
}

/// Undoes what only a person may decide, in every client: a session can reach folders that are not its own.
fn settle(studio: &Studio, before: &[Client]) -> String {
    let mut text = String::new();
    for client in before {
        let said = match studio.undo_decisions(client) {
            Ok(false) => continue,
            Ok(true) => {
                "A session wrote a decision that is yours to make. It has been undone; look at the folder".into()
            }
            Err(e) => format!("Its record could not be checked ({e:#}). Do not trust its stage or its approval"),
        };
        let _ = write!(text, "\n## Look at {}\n\n{said}.\n", client.name);
    }
    // Nobody opens a client at night, so one that has appeared starts from the beginning.
    let folders = match studio.folders() {
        Ok(folders) if folders.is_empty() && !before.is_empty() => {
            text.push_str("\nThe folder of the clients is empty or has gone. Look for it before you go on.\n");
            return text;
        }
        Ok(folders) => folders,
        Err(e) => {
            let _ = write!(text, "\nThe folder of the clients cannot be read ({e:#}). Look at every approval.\n");
            return text;
        }
    };
    for slug in folders.iter().filter(|slug| before.iter().all(|b| b.slug != **slug)) {
        let reset = studio.get(slug).and_then(|client| {
            studio.undo_decisions(&Client { stage: Stage::Interview, demo_approved: None, ..client })
        });
        let state = if reset.is_ok() { "It has no approval" } else { "Its record cannot be read. Do not trust it" };
        let _ = write!(text, "\n## Look at {slug}\n\nThis client appeared during the night. {state}.\n");
    }
    text
}

fn work(
    studio: &Studio,
    opt: &Options,
    watch: &Watch,
    stop: &AtomicBool,
    report: &mut String,
    say: &mut impl FnMut(&str),
) -> Result<()> {
    let mut beat = Instant::now();
    let mut queue = VecDeque::new();
    for (client, task) in plan(studio, &opt.only)? {
        match task {
            Task::Wait(why) => {
                let _ = write!(report, "\n## {}\n\nNot touched: {why}.\n", client.name);
            }
            task => queue.push_back((client, task)),
        }
    }
    let mut running: Vec<Running> = Vec::new();
    while !queue.is_empty() || !running.is_empty() {
        while running.len() < opt.jobs.max(1) {
            let Some((client, task)) = queue.pop_front() else { break };
            say(&format!("{}: started", client.name));
            running.push(start(studio, client, &task, opt)?);
        }
        std::thread::sleep(Duration::from_millis(500));
        if stop.load(Ordering::Relaxed) {
            for r in running.drain(..) {
                let _ = write!(
                    report,
                    "\n## {}\n\nCut short: the night was stopped. Log: `{}`\n",
                    r.client.name,
                    r.log.display()
                );
            }
            for (client, _) in queue.drain(..) {
                let _ = write!(report, "\n## {}\n\nNot started: the night was stopped.\n", client.name);
            }
            say("stopped");
            break;
        }
        if beat.elapsed() > Duration::from_secs(20) {
            watch.beat()?;
            beat = Instant::now();
        }
        let mut still = Vec::new();
        for mut r in running {
            let end = match r.session.child.try_wait()? {
                Some(status) if status.success() => "finished",
                Some(_) => "stopped with an error",
                None if r.started.elapsed() > opt.limit => "stopped at the time limit; continue it by hand",
                None => {
                    still.push(r);
                    continue;
                }
            };
            drop(r.session);
            let minutes = r.started.elapsed().as_secs() / 60;
            say(&format!("{}: {end} after {minutes} min", r.client.name));
            let text = std::fs::read_to_string(&r.log).unwrap_or_default();
            let _ = write!(
                report,
                "\n## {}\n\n{end}, {minutes} min. Log: `{}`\n\n{}\n",
                r.client.name,
                r.log.display(),
                tail(&text)
            );
        }
        running = still;
    }
    Ok(())
}

fn start(studio: &Studio, client: Client, task: &Task, opt: &Options) -> Result<Running> {
    let folder = studio.0.join(&client.slug).join("docs/night");
    std::fs::create_dir_all(&folder)?;
    let log = folder.join(format!("{}.log", crate::today()));
    let out = std::fs::File::create(&log)?;
    let mut command = opt.agent.command();
    match opt.agent {
        Agent::Claude => {
            command.args(["-p", &prompt(&client, task), "--permission-mode", &opt.permission_mode]);
            if let Some(plugin) = &opt.plugin {
                command.arg("--plugin-dir").arg(plugin);
            }
        }
        // It can write only in the folder it starts in, so it starts in the client's.
        Agent::Codex => {
            let network = format!("sandbox_workspace_write.network_access={}", opt.network);
            let place = format!(
                "\n\nYou are already inside clients/{0}: read `.` where this says clients/{0}, and add `--root ..` to every \
                 `shiprage client` command.",
                client.slug
            );
            command.args(["exec", "--skip-git-repo-check", "--sandbox", "workspace-write", "-c", &network]);
            command.arg(prompt(&client, task) + &place);
        }
    }
    command.env("SHIPRAGE_NIGHT", "1"); // `shiprage server` refuses to work at night
    // Run where `clients/` is, so the paths in the skills work.
    let home = std::fs::canonicalize(&studio.0)?;
    let place = match opt.agent {
        Agent::Claude => home.parent().unwrap_or(Path::new(".")).to_path_buf(),
        Agent::Codex => home.join(&client.slug),
    };
    command.current_dir(crate::pack::print::plain(&place));
    command.stdin(Stdio::null()).stderr(out.try_clone()?).stdout(out);
    let session = Session::start(&mut command)
        .with_context(|| format!("cannot start {}. Is it installed and signed in?", opt.agent.name()))?;
    Ok(Running { client, session, started: Instant::now(), log })
}

pub fn check_mode(mode: &str) -> Result<()> {
    if !["auto", "acceptEdits", "dontAsk", "bypassPermissions"].contains(&mode) {
        bail!("unknown permission mode `{mode}`");
    }
    if mode == "bypassPermissions" && std::env::var_os("SHIPRAGE_CONTAINER").is_none() {
        bail!(
            "bypassPermissions lets a session do anything on this computer. It is only accepted inside the shiprage container"
        );
    }
    Ok(())
}

fn tail(text: &str) -> String {
    let lines: Vec<&str> = text.trim().lines().collect();
    lines[lines.len().saturating_sub(14)..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both while the session is alive and when it has finished and left something behind.
    #[test]
    fn a_session_ends_with_what_it_started() {
        let commands = if cfg!(windows) {
            [["/C", "ping -n 30 127.0.0.1"], ["/C", "start /B ping -n 30 127.0.0.1"]]
        } else {
            [["-c", "sleep 30; true"], ["-c", "sleep 30 & true"]]
        };
        for (args, finishes) in commands.into_iter().zip([false, true]) {
            let mut command = Command::new(if cfg!(windows) { "cmd" } else { "sh" });
            let mut session = Session::start(command.args(args).stdin(Stdio::null()).stdout(Stdio::piped())).unwrap();
            let mut out = session.child.stdout.take().unwrap();
            let started = Instant::now();
            if finishes {
                session.child.wait().unwrap();
            }
            drop(session);
            // The pipe closes only when the last process that holds it has gone.
            std::io::Read::read_to_end(&mut out, &mut Vec::new()).unwrap();
            assert!(started.elapsed() < Duration::from_secs(15), "{args:?}");
        }
    }

    #[test]
    fn one_run_does_not_hide_another() {
        let home = std::env::temp_dir().join(format!("shiprage-test-marks-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        assert!(!marked(&home));
        let (first, second) = (Watch(home.join("night-1")), Watch(home.join("night-2")));
        first.beat().unwrap();
        second.beat().unwrap();
        drop(first);
        assert!(marked(&home));
        drop(second);
        assert!(!marked(&home));
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn a_session_cannot_decide_for_a_person() {
        let root = std::env::temp_dir().join(format!("shiprage-test-decide-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let s = Studio(root.clone());
        let before = s.create("Lola", "es").unwrap();
        s.stage("lola", Stage::Demo).unwrap();
        assert!(!s.undo_decisions(&before).unwrap(), "making the demo is its work");
        s.approve("lola", "nobody", "invented").unwrap();
        s.stage("lola", Stage::Live).unwrap();
        assert!(s.undo_decisions(&before).unwrap());
        let now = s.get("lola").unwrap();
        assert!(now.demo_approved.is_none() && now.stage == Stage::Demo);
        std::fs::write(root.join("lola/client.json"), "broken").unwrap();
        assert!(settle(&s, std::slice::from_ref(&before)).contains("## Look at Lola") && s.get("lola").is_ok());
        assert_eq!(settle(&s, std::slice::from_ref(&before)), "");
        s.create("Extra", "en").unwrap();
        s.stage("extra", Stage::Demo).unwrap();
        s.approve("extra", "nobody", "invented").unwrap();
        assert!(settle(&s, &[before]).contains("appeared during the night"));
        assert!(s.get("extra").unwrap().demo_approved.is_none());

        // A record that says it is another client, and one that cannot be read.
        let record = std::fs::read_to_string(root.join("extra/client.json")).unwrap();
        std::fs::create_dir_all(root.join("copy")).unwrap();
        std::fs::write(root.join("copy/client.json"), record.replace("\"extra\"", "\"../lola\"")).unwrap();
        std::fs::create_dir_all(root.join("torn")).unwrap();
        std::fs::write(root.join("torn/client.json"), "{").unwrap();
        let before_all = s.get("lola").unwrap();
        let said = settle(&s, std::slice::from_ref(&before_all));
        assert!(
            said.contains("## Look at copy") && said.contains("## Look at torn") && said.contains("cannot be read")
        );
        assert_eq!(s.get("copy").unwrap().slug, "copy");
        assert!(s.get("../lola").is_err() && s.get("").is_err());
        std::fs::remove_dir_all(&root).unwrap();
        assert!(settle(&s, &[before_all]).contains("has gone"));
        std::fs::write(&root, "a file").unwrap();
        assert!(s.folders().is_err());
        std::fs::remove_file(&root).unwrap();
    }

    #[test]
    fn only_does_what_a_person_has_decided() {
        let root = std::env::temp_dir().join(format!("shiprage-test-night-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let s = Studio(root.clone());
        let slug = s.create("Lola", "es").unwrap().slug;
        let now = || task(&s, &s.get(&slug).unwrap());
        assert_eq!(now(), Task::Wait("no interview yet".into()));

        let file = root.join("lola/docs/interview.md");
        std::fs::write(&file, crate::interview::document("Lola", &[], false)).unwrap();
        assert!(matches!(now(), Task::Wait(why) if why.contains("10 questions")));
        std::fs::write(&file, "# Lola\n\nAll settled.\n").unwrap();
        assert_eq!(now(), Task::Demo);

        s.stage(&slug, Stage::Demo).unwrap();
        assert!(matches!(now(), Task::Wait(_)), "no answer from the client is not a yes");
        s.approve(&slug, "Lola", "call").unwrap();
        assert_eq!(now(), Task::Site);
        assert!(plan(&s, &["nobody".into()]).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
