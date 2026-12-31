//! Finds out whether there is a newer shiprage, keeps its changelog, and installs it when a person says so.
//!
//! It asks GitHub for the latest release at most once a day and sends nothing about the user or the work.
//! `SHIPRAGE_NO_UPDATE_CHECK=1` turns the daily question off; `shiprage update` still works.
//! `hooks/update.mjs` reads and writes the same file.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

pub const REPO: &str = "https://github.com/soyrageagency/shiprage";
const LATEST: &str = "https://api.github.com/repos/soyrageagency/shiprage/releases/latest";
const DAY: u64 = 86_400;

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct State {
    /// Seconds since 1970.
    pub checked: u64,
    pub version: String,
    pub date: String,
    pub notes: String,
    /// Version whose changelog has been read in the terminal.
    pub seen: String,
    /// Version Claude Code has already mentioned.
    pub told: String,
}

impl State {
    fn file() -> Result<PathBuf> {
        Ok(crate::home()?.join("update.json"))
    }

    pub fn load() -> Self {
        let text = Self::file().ok().and_then(|f| std::fs::read_to_string(f).ok());
        text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        std::fs::create_dir_all(crate::home()?)?;
        Ok(std::fs::write(Self::file()?, serde_json::to_string_pretty(self)? + "\n")?)
    }

    pub fn is_news(&self) -> bool {
        newer(&self.version, env!("CARGO_PKG_VERSION"))
    }

    pub fn url(&self) -> String {
        format!("{REPO}/releases/tag/v{}", self.version)
    }
}

fn number(version: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = version.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

/// Anything that is not three numbers is not a release of ours.
fn newer(version: &str, current: &str) -> bool {
    matches!((number(version), number(current)), (Some(a), Some(b)) if a > b)
}

/// The notes are shown in a terminal: no control characters, no more than a person reads, and without the table
/// of files that ends the page on GitHub.
fn clean(notes: &str) -> String {
    let notes = notes.split("\n## Files").next().unwrap_or_default();
    let lines = notes.lines().take(200).map(|l| l.chars().filter(|c| !c.is_control()).take(600).collect::<String>());
    lines.collect::<Vec<_>>().join("\n").trim().into()
}

#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    body: Option<String>,
}

/// Asks GitHub now. `Ok(false)` when nothing has been published yet.
async fn ask(state: &mut State) -> Result<bool> {
    let res = crate::fetch::client(Duration::from_secs(6))?.get(LATEST).send().await.context("cannot reach GitHub")?;
    if res.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(false);
    }
    let text = crate::fetch::body(res.error_for_status().context("GitHub did not answer")?).await?;
    let answer: Answer = serde_json::from_str(&text).context("GitHub answered something unexpected")?;
    let version = answer.tag_name.trim_start_matches('v');
    if number(version).is_none() {
        bail!("the latest release has no version number");
    }
    state.version = version.into();
    state.date = answer.published_at.unwrap_or_default().chars().take(10).collect();
    state.notes = clean(&answer.body.unwrap_or_default());
    Ok(true)
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The question of every day, for the board. Being offline is not an error.
pub fn daily() -> Option<State> {
    let off = ["SHIPRAGE_NO_UPDATE_CHECK", "CI"].iter().any(|k| std::env::var_os(k).is_some_and(|v| !v.is_empty()));
    let mut state = State::load();
    if !off && now().saturating_sub(state.checked) > DAY {
        state.checked = now();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
        let _ = runtime.block_on(ask(&mut state));
        let _ = state.save();
    }
    state.is_news().then_some(state)
}

/// `shiprage update`: asks now, whatever day it is.
pub async fn check() -> Result<State> {
    let mut state = State::load();
    state.checked = now();
    ask(&mut state).await?;
    let _ = state.save();
    Ok(state)
}

/// The one that comes with Windows, by its whole path: by name, one left in the folder of a download could run.
pub(crate) fn powershell() -> Result<PathBuf> {
    let root = PathBuf::from(std::env::var_os("SystemRoot").context("SystemRoot is not set")?);
    let path = root.join("System32").join("WindowsPowerShell").join("v1.0").join("powershell.exe");
    if !path.is_absolute() || !path.is_file() {
        bail!("cannot find PowerShell in {}", root.display());
    }
    Ok(path)
}

/// Puts the new version where this one is, with the installer of the repository, which compares the SHA-256
/// and then runs `shiprage setup`, so Claude Code and Codex get the new plugin too.
pub fn install(state: &State) -> Result<()> {
    if std::env::var_os("SHIPRAGE_CONTAINER").is_some() {
        bail!("shiprage is inside its container. Update it outside: git pull, then docker compose build");
    }
    let exe = std::fs::canonicalize(std::env::current_exe()?)?;
    let exe = crate::pack::print::plain(&exe);
    let folder = exe.parent().context("cannot find where shiprage is installed")?;
    if folder.ends_with(Path::new(".cargo/bin")) {
        bail!("shiprage was installed with Rust. Update it with: cargo install --git {REPO} shiprage");
    }
    let (name, script): (_, &str) = if cfg!(windows) {
        ("install.ps1", include_str!("../../../install.ps1"))
    } else {
        ("install.sh", include_str!("../../../install.sh"))
    };
    // In the person's own folder: in a shared one, somebody else could put another script in its place.
    let home = crate::home()?;
    std::fs::create_dir_all(&home)?;
    let work = home.join(format!("update-{}-{}", std::process::id(), now()));
    std::fs::create_dir(&work)?;
    let file = work.join(name);
    std::fs::write(&file, script)?;
    // Windows does not let a program that is running be replaced, but it can be renamed.
    let old = exe.with_extension("old.exe");
    if cfg!(windows) {
        let _ = std::fs::remove_file(&old);
        std::fs::rename(&exe, &old).with_context(|| format!("cannot write in {}", folder.display()))?;
    }
    let mut command = if cfg!(windows) {
        let mut c = Command::new(powershell()?);
        c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]);
        c
    } else {
        Command::new("sh")
    };
    let done =
        command.arg(&file).env("SHIPRAGE_VERSION", format!("v{}", state.version)).env("SHIPRAGE_DIR", folder).status();
    let _ = std::fs::remove_dir_all(&work);
    if done.as_ref().is_ok_and(|s| s.success()) && exe.is_file() {
        return Ok(());
    }
    if cfg!(windows) && !exe.is_file() {
        std::fs::rename(&old, &exe).with_context(|| format!("put {} back by hand", old.display()))?;
    }
    bail!("the update did not finish. You still have the version you had. By hand: {}", state.url());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_higher_version_is_news() {
        assert!(newer("0.2.0", "0.1.9") && newer("0.10.0", "0.9.0") && newer("1.0.0", "0.99.99"));
        for version in ["0.1.0", "0.0.9", "", "2", "0.2.0-beta", "0.2.x", "../../x"] {
            assert!(!newer(version, "0.1.0"), "{version}");
        }
    }

    #[test]
    fn notes_cannot_move_the_cursor_or_fill_the_screen() {
        assert_eq!(clean("### Added\r\n- \u{1b}[2Jone\u{7}\n"), "### Added\n- [2Jone");
        assert_eq!(clean("- One\n\n## Files\n\n| a | b |"), "- One");
        assert_eq!(clean(&"x\n".repeat(900)).lines().count(), 200);
    }

    #[test]
    fn a_file_from_another_version_is_still_read() {
        let state: State = serde_json::from_str(r#"{"version":"9.0.0","new":1}"#).unwrap();
        assert!(state.is_news() && state.url().ends_with("/releases/tag/v9.0.0"));
    }
}
