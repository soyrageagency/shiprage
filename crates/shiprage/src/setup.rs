//! Installs shiprage for somebody who has never used a terminal: the program goes to its folder, the system
//! learns where it is, and Claude Code and Codex receive the plugin. Running it again repairs or updates.

use std::io::{IsTerminal, Write as _};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use anyhow::{Context, Result, bail};

use crate::agent::Agent;

mod plugin {
    include!(concat!(env!("OUT_DIR"), "/plugin.rs"));
}

pub struct Options {
    /// Do not ask before starting.
    pub yes: bool,
    /// Leave PATH and the Start menu as they are.
    pub no_path: bool,
}

/// Where the program lives. The same folders as install.sh and install.ps1.
fn folder() -> Result<PathBuf> {
    if let Some(named) = std::env::var_os("SHIPRAGE_DIR") {
        return Ok(named.into());
    }
    if cfg!(windows) {
        let data = std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?;
        return Ok(PathBuf::from(data).join("shiprage").join("bin"));
    }
    Ok(std::env::home_dir().context("cannot find your home folder")?.join(".local").join("bin"))
}

/// The folder the board opens in when nobody has chosen one.
fn workspace() -> Result<PathBuf> {
    Ok(std::env::home_dir().context("cannot find your home folder")?.join("shiprage"))
}

fn same(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Was the downloaded file opened with a double click? Then the window is ours alone and there is nobody to
/// type a command.
pub fn double_clicked() -> bool {
    #[cfg(windows)]
    {
        let mut ids = [0u32; 2];
        // SAFETY: the pointer and the length are those of `ids`.
        let sharing = unsafe { windows_sys::Win32::System::Console::GetConsoleProcessList(ids.as_mut_ptr(), 2) };
        let exe = std::env::current_exe().ok();
        let home = folder().ok();
        sharing == 1 && !matches!((exe.as_deref().and_then(Path::parent), home), (Some(a), Some(b)) if same(a, &b))
    }
    #[cfg(not(windows))]
    false
}

/// Everything, for a double click: it always waits before the window closes, and ends in the board.
pub fn welcome() -> Result<()> {
    let es = crate::tui::spanish();
    let done = run(&Options { yes: false, no_path: false });
    if let Err(e) = &done {
        println!("\n  {e:#}");
        pause(if es { "\n  Pulsa Enter para cerrar. " } else { "\n  Press Enter to close. " });
        return done;
    }
    pause(if es { "\n  Pulsa Enter para abrir shiprage. " } else { "\n  Press Enter to open shiprage. " });
    std::env::set_current_dir(workspace()?)?;
    crate::tui::run("clients".into(), None)
}

fn pause(text: &str) {
    print!("{text}");
    let _ = std::io::stdout().flush();
    let _ = std::io::stdin().read_line(&mut String::new());
}

pub fn run(opt: &Options) -> Result<()> {
    let es = crate::tui::spanish();
    let t = |en: &'static str, sp: &'static str| if es { sp } else { en };
    if std::env::var_os("SHIPRAGE_CONTAINER").is_some() {
        bail!("shiprage is already set up in its container");
    }
    let dir = folder()?;
    let found: Vec<Agent> = Agent::ALL.into_iter().filter(|a| a.find().is_some()).collect();
    println!("\n  shiprage {}\n", env!("CARGO_PKG_VERSION"));
    if !opt.yes && std::io::stdin().is_terminal() {
        println!("  {}", t("This will:", "Esto va a:"));
        println!("  - {} {}", t("put shiprage in", "poner shiprage en"), dir.display());
        for agent in &found {
            println!("  - {} {}", t("connect it to", "conectarlo a"), agent.name());
        }
        pause(t(
            "\n  Press Enter to install, or close this window. ",
            "\n  Pulsa Enter para instalar, o cierra esta ventana. ",
        ));
        println!();
    }

    let exe = place(&dir)?;
    println!("  ✓ {} {}", t("Installed in", "Instalado en"), exe.display());
    if !opt.no_path && std::env::var_os("SHIPRAGE_NO_PATH").is_none() {
        match register(&dir, &exe) {
            Ok(()) => println!(
                "  ✓ {}",
                t("Ready to use in any new terminal: shiprage", "Listo en cualquier terminal nueva: shiprage")
            ),
            Err(e) => println!(
                "  ! {} {}\n    {e:#}",
                t("Add this folder to your PATH:", "Añade esta carpeta a tu PATH:"),
                dir.display()
            ),
        }
    }

    let source = unpack(&crate::home()?)?;
    let mut ready = Vec::new();
    for agent in &found {
        print!("  … {} {}", t("Connecting to", "Conectando con"), agent.name());
        let _ = std::io::stdout().flush();
        match connect(*agent, &source) {
            Ok(()) => {
                println!("\r  ✓ {} {}   ", t("Connected to", "Conectado a"), agent.name());
                ready.push(*agent);
            }
            Err(e) => println!("\r  ! {}: {e:#}", agent.name()),
        }
    }
    if found.is_empty() {
        println!(
            "\n  {}",
            t(
                "One thing is missing: shiprage works inside Claude Code or Codex. Install one of them, sign in, and open\n  this again:",
                "Falta una cosa: shiprage trabaja dentro de Claude Code o de Codex. Instala uno de los dos, inicia sesión\n  y vuelve a abrir esto:",
            )
        );
        Agent::ALL.iter().for_each(|a| println!("  - {}: {}", a.name(), a.site()));
    }
    if !on_path("node") {
        println!(
            "\n  {} https://nodejs.org",
            t("To build websites you also need Node.js:", "Para hacer webs también necesitas Node.js:")
        );
    }
    if let Some(first) = ready.first() {
        println!(
            "\n  {} {} {}\n\n      {}",
            t("Now open", "Ahora abre"),
            first.name(),
            t("and write what you need, in your own words:", "y escribe lo que necesitas, con tus palabras:"),
            t("a website for a hair salon called Lola", "una web para una peluquería que se llama Lola")
        );
    }
    if ready.contains(&Agent::Codex) {
        println!(
            "\n  {}",
            t(
                "Codex asks you to approve the plugin's checks the first time. You can read them with /hooks.",
                "Codex te pide aprobar los controles del plugin la primera vez. Puedes leerlos con /hooks.",
            )
        );
    }
    if ready.len() < found.len() {
        bail!(t(
            "Something could not be connected. Run `shiprage setup` to try again.",
            "Algo no se ha podido conectar. Ejecuta `shiprage setup` para repetirlo."
        ));
    }
    Ok(())
}

/// Copies this program to its folder, unless it is already running from there.
fn place(dir: &Path) -> Result<PathBuf> {
    let me = std::env::current_exe()?;
    // Installed with cargo or by a package: that copy is the good one.
    if me.parent().is_some_and(|p| p.ends_with(Path::new(".cargo/bin"))) {
        return Ok(me);
    }
    let exe = dir.join(if cfg!(windows) { "shiprage.exe" } else { "shiprage" });
    if same(&me, &exe) {
        return Ok(exe);
    }
    std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    let new = dir.join(format!("shiprage-{}.new", std::process::id()));
    std::fs::copy(&me, &new).with_context(|| format!("cannot write in {}", dir.display()))?;
    // Windows does not let a program that is running be replaced, but it can be renamed.
    if cfg!(windows) && exe.is_file() {
        let old = exe.with_extension("old.exe");
        let _ = std::fs::remove_file(&old);
        std::fs::rename(&exe, &old).with_context(|| format!("cannot replace {}", exe.display()))?;
    }
    std::fs::rename(&new, &exe)?;
    Ok(exe)
}

/// PATH and the Start menu. The text of PATH is kept as it is, with its variables unexpanded.
#[cfg(windows)]
fn register(dir: &Path, exe: &Path) -> Result<()> {
    let work = workspace()?;
    std::fs::create_dir_all(&work)?;
    let script = r#"$ErrorActionPreference = 'Stop'
$key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment')
$path = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
if (-not ($path -split ';' | Where-Object { [Environment]::ExpandEnvironmentVariables($_).TrimEnd('\') -eq $env:SR_DIR })) {
  $key.SetValue('Path', (@($path.TrimEnd(';'), $env:SR_DIR) | Where-Object { $_ }) -join ';', 'ExpandString')
  # Setting any variable this way tells the open windows that something changed.
  [Environment]::SetEnvironmentVariable('SHIPRAGE_SETUP', $null, 'User')
}
$link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path ([Environment]::GetFolderPath('Programs')) 'shiprage.lnk'))
$link.TargetPath = $env:SR_EXE
$link.WorkingDirectory = $env:SR_WORK
$link.Save()"#;
    let out = std::process::Command::new(crate::update::powershell()?)
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("SR_DIR", dir)
        .env("SR_EXE", exe)
        .env("SR_WORK", work)
        .stdin(Stdio::null())
        .output()?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("PowerShell did not answer"));
    }
    Ok(())
}

#[cfg(unix)]
fn register(dir: &Path, _: &Path) -> Result<()> {
    std::fs::create_dir_all(workspace()?)?;
    let paths = std::env::var_os("PATH").unwrap_or_default();
    if std::env::split_paths(&paths).any(|p| same(&p, dir)) {
        return Ok(());
    }
    let home = std::env::home_dir().context("cannot find your home folder")?;
    let shell = std::env::var("SHELL").unwrap_or_default();
    let files: &[&str] = if shell.ends_with("zsh") {
        &[".zshrc"]
    } else if shell.ends_with("bash") {
        &[".bashrc", ".profile"]
    } else {
        &[".profile"]
    };
    let line = format!("export PATH=\"{}:$PATH\" # shiprage", dir.display());
    for file in files {
        let file = home.join(file);
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", file.display())),
        };
        if !text.contains(&line) {
            let mut end = std::fs::OpenOptions::new().append(true).create(true).open(&file)?;
            writeln!(end, "{}{line}", if text.is_empty() || text.ends_with('\n') { "" } else { "\n" })?;
        }
    }
    Ok(())
}

fn on_path(program: &str) -> bool {
    let paths = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&paths).any(|p| p.join(program).is_file() || p.join(format!("{program}.exe")).is_file())
}

/// Writes the plugin this program carries. The old copy is replaced whole, so no file of another version stays.
fn unpack(home: &Path) -> Result<PathBuf> {
    let (folder, new) = (home.join("plugin"), home.join(format!("plugin-{}", std::process::id())));
    for (name, bytes) in plugin::FILES {
        let file = new.join(name);
        std::fs::create_dir_all(file.parent().unwrap_or(&new))?;
        std::fs::write(&file, bytes).with_context(|| format!("cannot write {}", file.display()))?;
    }
    if folder.exists() {
        std::fs::remove_dir_all(&folder).with_context(|| format!("cannot replace {}", folder.display()))?;
    }
    std::fs::rename(&new, &folder)?;
    Ok(folder)
}

/// Gives the plugin to a program, with that program's own commands.
fn connect(agent: Agent, source: &Path) -> Result<()> {
    let source = source.to_string_lossy();
    let call = |args: &[&str]| -> Result<()> {
        let out = agent.command().args(args).stdin(Stdio::null()).output()?;
        if out.status.success() {
            return Ok(());
        }
        let said = [out.stderr, out.stdout].concat();
        let said = String::from_utf8_lossy(&said);
        let line = said.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("it did not say why");
        bail!("{}", line.chars().filter(|c| !c.is_control()).take(300).collect::<String>())
    };
    let add = ["plugin", "marketplace", "add", &source];
    if call(&add).is_err() {
        // The same name, from GitHub or from another folder.
        let _ = call(&["plugin", "marketplace", "remove", "nowrage"]);
        call(&add)?;
    }
    match agent {
        Agent::Claude => {
            call(&["plugin", "marketplace", "update", "nowrage"])?;
            call(&["plugin", "install", "shiprage@nowrage"])?;
            // Installing does not replace an older version.
            call(&["plugin", "update", "shiprage@nowrage"])
        }
        Agent::Codex => call(&["plugin", "add", "shiprage@nowrage"]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_carries_the_whole_plugin_and_nothing_private() {
        let names: Vec<&str> = plugin::FILES.iter().map(|(n, _)| *n).collect();
        for needed in [
            ".claude-plugin/plugin.json",
            ".claude-plugin/marketplace.json",
            "hooks/hooks.json",
            "skills/new/SKILL.md",
            "agents/design-reviewer.md",
            "templates/server/harden.sh",
            "studio/kit3d.py",
        ] {
            assert!(names.contains(&needed), "{needed}");
        }
        assert!(!names.iter().any(|n| n.contains("node_modules") || n.ends_with("/.env")));
    }

    /// Codex leaves out, without a word, what uses the variables of Claude Code's commands.
    #[test]
    fn every_skill_works_in_both_programs() {
        for (name, bytes) in plugin::FILES.iter().filter(|(n, _)| n.ends_with(".md") && !n.starts_with("templates")) {
            let text = std::str::from_utf8(bytes).unwrap();
            assert!(!text.contains("$ARGUMENTS"), "{name}");
            if name.ends_with("SKILL.md") {
                let folder = name.split('/').nth(1).unwrap();
                assert!(text.replace('\r', "").starts_with(&format!("---\nname: {folder}\n")), "{name}");
            }
        }
    }

    #[test]
    fn a_new_version_leaves_no_file_of_the_old_one() {
        let home = std::env::temp_dir().join(format!("shiprage-test-unpack-{}", std::process::id()));
        std::fs::create_dir_all(home.join("plugin")).unwrap();
        std::fs::write(home.join("plugin/old.md"), "old").unwrap();
        let folder = unpack(&home).unwrap();
        assert!(folder.join("skills/new/SKILL.md").is_file() && !folder.join("old.md").exists());
        std::fs::remove_dir_all(&home).unwrap();
    }
}
