//! `PROJECT.md`: what a project is and how it is put together, for developers and for AI agents.
//!
//! People write the reasons. The engine writes what goes stale (stack, commands, folders) and
//! keeps the descriptions already there, so the document can be refreshed at any time.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::Value;

const START: &str = "<!-- shiprage:map -->";
const END: &str = "<!-- /shiprage:map -->";
const TODO: &str = "TODO: describe";
pub(crate) const SKIP: [&str; 10] =
    ["node_modules", "dist", "build", "target", "coverage", "vendor", "__pycache__", "delivery", "out", "tmp"];
const DEPTH: usize = 3;

const TEMPLATE: &str = "# {name}

## What this is

TODO: the business, who visits the site and the one action it exists for.

{map}

## How it works

TODO: how a page is built, from content to HTML. Where the data comes from and where forms go.

## Design system

TODO: typefaces, colours, spacing, the easing curve, and the file that declares them. The one idea.

## Decisions

| Date | Decision | Reason | Rejected |
|---|---|---|---|

## Rules for changes

TODO: what must not change without asking, the performance budget, and how to check the work.

## Common tasks

TODO: add a page, change a price, add a language, publish.
";

const AGENTS: &str = "# Instructions for AI agents

Read [PROJECT.md](PROJECT.md) before changing anything: it says what this project is, how it is
built and which rules it follows. Then read `docs/memory.md` if it exists.

- Follow the structure and the design system described there. Do not add a second way to do something.
- After adding, moving or removing folders, scripts or dependencies, run `shiprage map` and describe
  what is new.
- Record decisions in PROJECT.md with their reason.
";

/// Refreshes the document and returns what is still undescribed.
pub fn write(root: &Path) -> Result<Vec<String>> {
    let file = root.join("PROJECT.md");
    let old = std::fs::read_to_string(&file).ok();
    let name = name(root)?;
    let new = render(root, &name, old.as_deref())?;
    std::fs::write(&file, &new)?;
    for (path, text) in [("AGENTS.md", AGENTS), ("CLAUDE.md", "@AGENTS.md\n@PROJECT.md\n")] {
        let path = root.join(path);
        if !path.exists() {
            std::fs::write(path, text)?;
        }
    }
    let mut todo = pending(&new);
    let log = root.join("CHANGELOG.md");
    if !log.exists() {
        std::fs::write(&log, format!("# Changelog\n\n## 0.1.0 - {}\n\n- First version\n", crate::today()))?;
        todo.push("CHANGELOG.md: the date the project began and what the first version has".into());
    }
    Ok(todo)
}

/// Adds a line to the changelog: to the version of today, or to a new one.
pub fn log(root: &Path, change: &str) -> Result<String> {
    let file = root.join("CHANGELOG.md");
    let old = std::fs::read_to_string(&file).unwrap_or_else(|_| "# Changelog\n".into()).replace("\r\n", "\n");
    let (version, text) = logged(&old, change.trim(), &crate::today());
    std::fs::write(&file, text)?;
    Ok(version)
}

fn logged(old: &str, change: &str, today: &str) -> (String, String) {
    let at = old.find("\n## ").map_or(old.len(), |i| i + 1);
    let title = old[at..].lines().next().unwrap_or_default();
    let version = title.trim_start_matches("## ").split(" - ").next().unwrap_or_default().trim_matches(['[', ']']);
    if title.ends_with(today) {
        // After the last line of this version.
        let end = old[at + 3..].find("\n## ").map_or(old.len(), |i| at + 3 + i);
        return (version.into(), format!("{}\n- {change}\n{}", old[..end].trim_end(), &old[end..]));
    }
    let mut parts: Vec<u32> = version.split('.').filter_map(|p| p.parse().ok()).collect();
    match parts.last_mut() {
        Some(last) => *last += 1,
        None => parts = vec![0, 1, 0],
    }
    let version = parts.iter().map(u32::to_string).collect::<Vec<_>>().join(".");
    let text = format!("{}\n\n## {version} - {today}\n\n- {change}\n\n{}", old[..at].trim_end(), &old[at..]);
    (version, text.trim_end().to_string() + "\n")
}

/// For CI: fails when the document no longer matches the project.
pub fn check(root: &Path) -> Result<()> {
    let old = std::fs::read_to_string(root.join("PROJECT.md")).context("there is no PROJECT.md. Run `shiprage map`")?;
    let new = render(root, &name(root)?, Some(&old))?;
    let facts = |text: &str| text.lines().filter(|l| !l.starts_with("Build record")).collect::<Vec<_>>().join("\n");
    if facts(&old.replace("\r\n", "\n")) != facts(&new) {
        bail!("PROJECT.md does not match the project any more. Run `shiprage map`");
    }
    let todo = pending(&new);
    if !todo.is_empty() {
        bail!("PROJECT.md is unfinished:\n  {}", todo.join("\n  "));
    }
    Ok(())
}

/// Reads the build record back: tool, version, project and date.
pub fn verify(root: &Path) -> Result<String> {
    let text = std::fs::read_to_string(root.join("PROJECT.md")).context("there is no PROJECT.md")?;
    let code = text.lines().find_map(|l| l.strip_prefix("Build record: `")).and_then(|l| l.split('`').next());
    crate::tables::open(code.context("PROJECT.md has no build record")?).context("the build record was altered")
}

fn pending(text: &str) -> Vec<String> {
    let mut section = "";
    let mut out = Vec::new();
    for line in text.lines() {
        section = line.strip_prefix("## ").unwrap_or(section);
        if line.contains(TODO) {
            out.push(line.split('|').nth(1).unwrap_or(line).trim().to_string());
        } else if line.starts_with("TODO") {
            out.push(format!("section \"{section}\""));
        }
    }
    out
}

fn name(root: &Path) -> Result<String> {
    if let Some(n) = package(root)["name"].as_str() {
        return Ok(n.into());
    }
    let full = std::fs::canonicalize(root).with_context(|| format!("cannot open {}", root.display()))?;
    Ok(full.file_name().map_or("project".into(), |n| n.to_string_lossy().into_owned()))
}

fn package(root: &Path) -> Value {
    std::fs::read_to_string(root.join("package.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn render(root: &Path, name: &str, old: Option<&str>) -> Result<String> {
    let old = old.map(|t| t.replace("\r\n", "\n"));
    let split = old.as_deref().map(|t| {
        let start = t.find(START)?;
        let end = start + t[start..].find(END)? + END.len();
        Some((start, end))
    });
    let known = match (&old, split) {
        (Some(t), Some(Some((a, b)))) => purposes(&t[a..b]),
        _ => BTreeMap::new(),
    };
    let map = map(root, name, &known)?;
    Ok(match (old, split) {
        (Some(t), Some(Some((a, b)))) => format!("{}{map}{}", &t[..a], &t[b..]),
        // Someone else's document: add to it, change nothing.
        (Some(t), _) => format!("{}\n\n{map}\n", t.trim_end()),
        _ => TEMPLATE.replace("{name}", name).replace("{map}", &map),
    })
}

fn purposes(block: &str) -> BTreeMap<String, String> {
    block
        .lines()
        .filter_map(|l| {
            let mut cells = l.strip_prefix("| `")?.trim_end().trim_end_matches('|').splitn(2, "` |");
            Some((cells.next()?.to_string(), cells.next()?.trim().to_string()))
        })
        .collect()
}

fn map(root: &Path, name: &str, known: &BTreeMap<String, String>) -> Result<String> {
    let mut o = format!("{START}\n");
    let package = package(root);
    let row = |o: &mut String, key: &str| {
        let _ = writeln!(o, "| `{key}` | {} |", known.get(key).filter(|p| !p.is_empty()).map_or(TODO, |p| p));
    };

    let libraries: Vec<String> = ["dependencies", "devDependencies"]
        .iter()
        .filter_map(|k| package[k].as_object())
        .flatten()
        .map(|(k, v)| format!("{k} {}", v.as_str().unwrap_or("?")))
        .collect();
    if !libraries.is_empty() {
        let _ = write!(o, "## Stack\n\n| Library | Used for |\n|---|---|\n");
        libraries.iter().for_each(|l| {
            // The version may change; what the library is for does not.
            let library = l.rsplit_once(' ').map_or(l.as_str(), |(n, _)| n);
            let old = known.iter().find(|(k, _)| k.rsplit_once(' ').is_some_and(|(n, _)| n == library));
            let _ = writeln!(o, "| `{l}` | {} |", old.map_or(TODO, |(_, p)| p));
        });
        o.push('\n');
    }
    if let Some(scripts) = package["scripts"].as_object().filter(|s| !s.is_empty()) {
        let manager = package["packageManager"].as_str().and_then(|p| p.split('@').next()).unwrap_or("pnpm");
        let _ = write!(o, "## Commands\n\n| Command | What it does |\n|---|---|\n");
        for script in scripts.keys() {
            row(&mut o, &format!("{manager} {script}"));
        }
        o.push('\n');
    }
    let _ = write!(o, "## Structure\n\n| Folder | Contents |\n|---|---|\n");
    let mut folders = Vec::new();
    walk(root, "", 1, &mut folders)?;
    folders.iter().for_each(|f| row(&mut o, f));

    let record = format!("{}|shiprage {}|{name}|{}", crate::table('n'), env!("CARGO_PKG_VERSION"), crate::today());
    let _ = write!(o, "\nBuild record: `{}`\n{END}", crate::tables::seal(&record));
    Ok(o)
}

fn walk(at: &Path, prefix: &str, depth: usize, out: &mut Vec<String>) -> Result<()> {
    let mut names: Vec<String> = std::fs::read_dir(at)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| (!n.starts_with('.') || n == ".github") && !SKIP.contains(&n.as_str()))
        .collect();
    names.sort();
    for name in names {
        let path = format!("{prefix}{name}/");
        out.push(path.clone());
        if depth < DEPTH {
            walk(&at.join(&name), &path, depth + 1, out)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_what_people_wrote_and_notices_what_changed() {
        let root = std::env::temp_dir().join(format!("shiprage-test-map-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src/pages")).unwrap();
        std::fs::create_dir_all(root.join("node_modules/x")).unwrap();
        let package =
            |v: &str| format!(r#"{{"name":"lola","scripts":{{"dev":"astro dev"}},"dependencies":{{"astro":"{v}"}}}}"#);
        std::fs::write(root.join("package.json"), package("^7.0.0")).unwrap();

        let todo = write(&root).unwrap();
        assert!(todo.contains(&"`src/pages/`".to_string()) && todo.iter().all(|t| !t.contains("node_modules")));
        assert!(check(&root).is_err(), "unfinished");

        // A person fills it in.
        let file = root.join("PROJECT.md");
        let text = std::fs::read_to_string(&file).unwrap();
        let done = text.lines().map(|l| if l.starts_with("TODO") { "Done." } else { l }).collect::<Vec<_>>().join("\n");
        std::fs::write(&file, done.replace(TODO, "Written by hand") + "\n").unwrap();
        check(&root).unwrap();

        // The version moves and a folder appears: descriptions stay, the new folder is asked for.
        std::fs::write(root.join("package.json"), package("^8.0.0")).unwrap();
        std::fs::create_dir(root.join("src/content")).unwrap();
        assert!(check(&root).is_err());
        assert_eq!(write(&root).unwrap(), ["`src/content/`"]);
        assert!(std::fs::read_to_string(&file).unwrap().contains("| `astro ^8.0.0` | Written by hand |"));
        assert!(verify(&root).unwrap().contains("|lola|"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn adds_to_an_existing_document_without_touching_it() {
        let root = std::env::temp_dir().join(format!("shiprage-test-map2-{}", std::process::id()));
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("PROJECT.md"), "# Mine\n\nMy words.\n").unwrap();
        std::fs::write(root.join("CLAUDE.md"), "mine").unwrap();
        write(&root).unwrap();
        assert!(std::fs::read_to_string(root.join("PROJECT.md")).unwrap().starts_with("# Mine\n\nMy words.\n\n"));
        assert_eq!(std::fs::read_to_string(root.join("CLAUDE.md")).unwrap(), "mine");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_change_joins_the_version_of_the_day_or_opens_one() {
        let (version, first) = logged("# Changelog\n", "Begin", "2026-12-01");
        assert_eq!((version.as_str(), first.as_str()), ("0.1.0", "# Changelog\n\n## 0.1.0 - 2026-12-01\n\n- Begin\n"));
        let (_, same) = logged(&first, "More", "2026-12-01");
        assert!(same.ends_with("- Begin\n- More\n"));
        let (version, next) = logged(&same, "Prices", "2026-12-30");
        assert!(version == "0.1.1" && next.starts_with("# Changelog\n\n## 0.1.1 - 2026-12-30\n\n- Prices\n\n## 0.1.0"));
        let (_, both) = logged(&next, "Photos", "2026-12-30");
        assert!(both.contains("- Prices\n- Photos\n\n## 0.1.0"));
    }
}
