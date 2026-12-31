//! A studio with several clients at once: one folder, one record and one memory for each.
//!
//! Every client owns its files, so agents working in parallel never write to the same place. The
//! record also holds the rule that matters most: the real site starts after the client says yes
//! to a demo.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

const FIRST_PORT: u16 = 4401;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    #[default]
    Interview,
    Direction,
    /// A labelled proposal the client can open. Not the real site.
    Demo,
    /// The real site. Needs an approved demo.
    Build,
    Launch,
    Live,
}

impl Stage {
    fn next(self) -> &'static str {
        match self {
            Stage::Interview => "finish docs/interview.md",
            Stage::Direction => "choose a direction, then build the demo",
            Stage::Demo => "waiting for the client's answer to the demo",
            Stage::Build => "build the real site, then the craft gate",
            Stage::Launch => "launch gate and cutover",
            Stage::Live => "handoff and follow-up",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Approval {
    pub by: String,
    /// Where the yes can be found: a message, an email, a call.
    pub how: String,
    pub date: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Client {
    pub name: String,
    pub slug: String,
    pub language: String,
    pub stage: Stage,
    /// Development server port, different for each client so several can run at once.
    pub port: u16,
    pub demo_approved: Option<Approval>,
    pub created: String,
    pub updated: String,
}

/// The folder that holds every client.
pub struct Studio(pub PathBuf);

impl Studio {
    pub fn create(&self, name: &str, language: &str) -> Result<Client> {
        let slug = slug(name);
        if slug.is_empty() {
            bail!("`{name}` has no letters or numbers to name a folder with");
        }
        let home = self.0.join(&slug);
        if home.exists() {
            bail!("{} already exists", home.display());
        }
        let port = self.list()?.iter().map(|c| c.port + 1).max().unwrap_or(FIRST_PORT);
        for folder in ["docs", "demo", "site", "brand"] {
            std::fs::create_dir_all(home.join(folder))?;
        }
        let today = crate::today();
        std::fs::write(
            home.join("docs/memory.md"),
            format!(
                "# {name}: memory\n\nWhat a new session has to know. Newest last. Decisions, tastes, promises and \
                 corrections; never passwords.\n\n- {today}: project opened\n"
            ),
        )?;
        let client = Client {
            name: name.trim().into(),
            slug,
            language: language.into(),
            stage: Stage::Interview,
            port,
            demo_approved: None,
            created: today.clone(),
            updated: today,
        };
        self.save(&client)?;
        Ok(client)
    }

    pub fn list(&self) -> Result<Vec<Client>> {
        let mut clients = self.folders()?.iter().map(|slug| self.get(slug)).collect::<Result<Vec<_>>>()?;
        clients.sort_by(|a, b| a.stage.cmp(&b.stage).then_with(|| a.slug.cmp(&b.slug)));
        Ok(clients)
    }

    /// Names of the folders that hold a client, whether or not its record can be read.
    pub(crate) fn folders(&self) -> Result<Vec<String>> {
        use std::io::ErrorKind::{NotADirectory, NotFound};
        let entries = match std::fs::read_dir(&self.0) {
            Ok(entries) => entries,
            Err(e) if e.kind() == NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", self.0.display())),
        };
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry?;
            // A record that is there and cannot be read still counts.
            let record = std::fs::metadata(entry.path().join("client.json"));
            if !matches!(&record, Err(e) if matches!(e.kind(), NotFound | NotADirectory)) {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        Ok(names)
    }

    /// A client is its folder: the name written in the record does not count.
    pub fn get(&self, slug: &str) -> Result<Client> {
        let mut parts = Path::new(slug).components();
        if !matches!((parts.next(), parts.next()), (Some(std::path::Component::Normal(_)), None)) {
            bail!("`{slug}` is not the name of a client");
        }
        let file = self.0.join(slug).join("client.json");
        if !file.is_file() {
            bail!("no client `{slug}` in {}. See `shiprage client list`", self.0.display());
        }
        Ok(Client { slug: slug.into(), ..read(&file)? })
    }

    pub fn note(&self, slug: &str, text: &str) -> Result<()> {
        self.get(slug)?;
        let file = self.0.join(slug).join("docs/memory.md");
        let mut memory = std::fs::read_to_string(&file).unwrap_or_default();
        if !memory.is_empty() && !memory.ends_with('\n') {
            memory.push('\n');
        }
        let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let _ = writeln!(memory, "- {}: {one_line}", crate::today());
        Ok(std::fs::write(file, memory)?)
    }

    pub fn approve(&self, slug: &str, by: &str, how: &str) -> Result<Client> {
        somebody_is_there(crate::night::working())?;
        let mut client = self.get(slug)?;
        if client.stage != Stage::Demo {
            bail!("{} is at `{:?}`. A client can only approve a demo they have seen", client.name, client.stage);
        }
        if by.trim().is_empty() || how.trim().is_empty() {
            bail!("say who approved and where: --by \"Marta, owner\" --how \"WhatsApp, 3 May\"");
        }
        client.demo_approved = Some(Approval { by: by.trim().into(), how: how.trim().into(), date: crate::today() });
        self.save(&client)?;
        self.note(slug, &format!("demo approved by {} ({})", by.trim(), how.trim()))?;
        Ok(client)
    }

    pub fn stage(&self, slug: &str, stage: Stage) -> Result<Client> {
        if stage >= Stage::Launch {
            somebody_is_there(crate::night::working())?;
        }
        let mut client = self.get(slug)?;
        if stage >= Stage::Build && client.demo_approved.is_none() {
            bail!(
                "the real site needs an approved demo. When the client says yes: \
                 shiprage client approve {slug} --by \"who\" --how \"where they said it\""
            );
        }
        // Going back to a demo means showing something new, which needs a new yes.
        if stage <= Stage::Demo {
            client.demo_approved = None;
        }
        if client.stage != stage {
            client.stage = stage;
            client.updated = crate::today();
            self.save(&client)?;
            self.note(slug, &format!("stage: {}", serde_json::to_value(stage)?.as_str().unwrap_or_default()))?;
        }
        Ok(client)
    }

    /// After a session without a person: an approval or a launch that appeared in the record during it was not
    /// given by anybody, whoever wrote it. Says whether something was put back.
    pub(crate) fn undo_decisions(&self, before: &Client) -> Result<bool> {
        let Ok(mut now) = self.get(&before.slug) else {
            self.save(before)?;
            return Ok(true);
        };
        let given = now.demo_approved.is_some() && now.demo_approved != before.demo_approved;
        let last = if before.demo_approved.is_some() { Stage::Build } else { Stage::Demo };
        let far = now.stage > last.max(before.stage);
        if !given && !far {
            return Ok(false);
        }
        // Only the stage is taken from a record that cannot be trusted.
        now = Client { stage: if far { last.max(before.stage) } else { now.stage }, ..before.clone() };
        self.save(&now)?;
        Ok(true)
    }

    fn save(&self, client: &Client) -> Result<()> {
        let client = Client { updated: crate::today(), ..client.clone() };
        let file = self.0.join(&client.slug).join("client.json");
        // Replaced in one step: another agent may be reading the board right now.
        let folder = self.0.join(&client.slug);
        if std::fs::symlink_metadata(&folder)?.is_symlink() {
            bail!("{} is a link, not a folder", folder.display());
        }
        replace(&file, &(serde_json::to_string_pretty(&client)? + "\n"))
    }
}

/// The yes of a client and the launch are written down by a person.
fn somebody_is_there(night: bool) -> Result<()> {
    if night {
        bail!("night work is going on, and it cannot approve or launch. Do it when it ends");
    }
    Ok(())
}

/// Writes a file whole. The draft must be new: a link left with either name is replaced, never followed.
pub(crate) fn replace(file: &Path, text: &str) -> Result<()> {
    let draft = file.with_extension(format!("{}.tmp", std::process::id()));
    let _ = std::fs::remove_file(&draft);
    let mut new = std::fs::OpenOptions::new().write(true).create_new(true).open(&draft)?;
    std::io::Write::write_all(&mut new, text.as_bytes())?;
    drop(new);
    std::fs::rename(&draft, file).with_context(|| format!("cannot write {}", file.display()))
}

fn read(file: &Path) -> Result<Client> {
    let text = std::fs::read_to_string(file)?;
    serde_json::from_str(&text).with_context(|| format!("{} is not a client record", file.display()))
}

pub fn board(clients: &[Client]) -> String {
    if clients.is_empty() {
        return "No clients yet. Start one: shiprage client new \"Name\"".into();
    }
    let mut o = String::from(
        "| Client | Folder | Stage | Demo approved | Port | Updated | Next |\n|---|---|---|---|---|---|---|\n",
    );
    for c in clients {
        let yes = c.demo_approved.as_ref().map_or("no".into(), |a| format!("{}, {}", a.by, a.date));
        let next = match (c.stage, &c.demo_approved) {
            (Stage::Demo, Some(_)) => "start the real site",
            _ => c.stage.next(),
        };
        let stage = format!("{:?}", c.stage).to_lowercase();
        let _ = writeln!(o, "| {} | {} | {stage} | {yes} | {} | {} | {next} |", c.name, c.slug, c.port, c.updated);
    }
    o.trim_end().into()
}

/// `Peluquería Núñez & Hijos` becomes `peluqueria-nunez-hijos`.
fn slug(name: &str) -> String {
    let plain: String = name
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            c => c,
        })
        .collect();
    let words = plain.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    words.collect::<Vec<_>>().join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn studio(name: &str) -> Studio {
        let root = std::env::temp_dir().join(format!("shiprage-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        Studio(root)
    }

    #[test]
    fn the_real_site_waits_for_an_approved_demo() {
        let s = studio("approval");
        let c = s.create("Peluquería Núñez & Hijos", "es").unwrap();
        assert_eq!((c.slug.as_str(), c.port), ("peluqueria-nunez-hijos", FIRST_PORT));
        assert!(s.stage(&c.slug, Stage::Build).is_err());
        assert!(s.approve(&c.slug, "Marta", "call").is_err(), "nothing to approve yet");
        s.stage(&c.slug, Stage::Demo).unwrap();
        assert!(s.stage(&c.slug, Stage::Launch).is_err());
        s.approve(&c.slug, "Marta, owner", "WhatsApp").unwrap();
        assert_eq!(s.stage(&c.slug, Stage::Build).unwrap().stage, Stage::Build);
        // A new demo needs a new yes.
        s.stage(&c.slug, Stage::Demo).unwrap();
        assert!(s.stage(&c.slug, Stage::Build).is_err());
        let memory = std::fs::read_to_string(s.0.join(&c.slug).join("docs/memory.md")).unwrap();
        assert!(memory.contains("demo approved by Marta, owner (WhatsApp)"));
        std::fs::remove_dir_all(&s.0).unwrap();
    }

    #[test]
    fn the_night_cannot_say_yes_for_a_client() {
        assert!(somebody_is_there(false).is_ok());
        assert!(somebody_is_there(true).unwrap_err().to_string().contains("cannot approve"));
    }

    #[test]
    fn clients_do_not_share_folders_or_ports() {
        let s = studio("ports");
        assert!(s.list().unwrap().is_empty());
        let (a, b) = (s.create("Onda", "es").unwrap(), s.create("Grapa", "en").unwrap());
        assert_ne!(a.port, b.port);
        assert!(s.create("onda", "es").is_err());
        assert_eq!(s.list().unwrap().len(), 2);
        assert!(board(&s.list().unwrap()).contains("| Grapa | grapa | interview | no |"));
        std::fs::remove_dir_all(&s.0).unwrap();
    }
}
