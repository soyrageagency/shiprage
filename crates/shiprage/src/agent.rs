//! The programs that do the thinking: Claude Code and Codex. Both read the same plugin.

use std::path::PathBuf;
use std::process::Command;

#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum Agent {
    Claude,
    Codex,
}

impl Agent {
    pub const ALL: [Agent; 2] = [Agent::Claude, Agent::Codex];

    pub fn name(self) -> &'static str {
        match self {
            Agent::Claude => "Claude Code",
            Agent::Codex => "Codex",
        }
    }

    pub fn site(self) -> &'static str {
        match self {
            Agent::Claude => "https://code.claude.com",
            Agent::Codex => "https://developers.openai.com/codex",
        }
    }

    /// Where it is installed: the variable that says so, PATH, and the folders installers use before a new
    /// terminal knows about them.
    pub fn find(self) -> Option<PathBuf> {
        let (program, named) = match self {
            Agent::Claude => ("claude", "SHIPRAGE_CLAUDE"),
            Agent::Codex => ("codex", "SHIPRAGE_CODEX"),
        };
        if let Some(path) = std::env::var_os(named) {
            return Some(path.into()).filter(|p: &PathBuf| p.is_file());
        }
        let mut folders: Vec<PathBuf> = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
        if let Some(home) = std::env::home_dir() {
            folders.push(home.join(".local").join("bin"));
        }
        if let Some(data) = std::env::var_os("APPDATA").filter(|_| cfg!(windows)) {
            folders.push(PathBuf::from(data).join("npm"));
        }
        if cfg!(unix) {
            folders.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
        }
        let ends: &[&str] = if cfg!(windows) { &[".exe", ".cmd"] } else { &[""] };
        folders.iter().flat_map(|f| ends.iter().map(move |e| f.join(format!("{program}{e}")))).find(|p| p.is_file())
    }

    /// The one named in SHIPRAGE_AGENT, or the first that is installed.
    pub fn preferred() -> Option<Self> {
        let named = std::env::var("SHIPRAGE_AGENT").unwrap_or_default().to_lowercase();
        match named.as_str() {
            "claude" => Some(Agent::Claude),
            "codex" => Some(Agent::Codex),
            _ => Self::ALL.into_iter().find(|a| a.find().is_some()),
        }
    }

    pub fn command(self) -> Command {
        Command::new(self.find().unwrap_or_else(|| if self == Agent::Claude { "claude" } else { "codex" }.into()))
    }

    /// What to write to go on with a client.
    pub fn resume(self, slug: &str) -> String {
        match self {
            Agent::Claude => format!("/shiprage:clients {slug}"),
            Agent::Codex => format!("$shiprage:clients {slug}"),
        }
    }
}
