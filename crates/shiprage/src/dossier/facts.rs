//! What the technical document can read from the project itself, so nobody has to type it or keep it true.

use std::path::{Path, PathBuf};

/// One container of the compose file.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Service {
    pub name: String,
    /// Empty when the project builds it.
    pub image: String,
    pub networks: Vec<String>,
    /// Published on the server, so visitors reach it.
    pub open: bool,
    pub memory: String,
}

#[derive(Default, Debug, PartialEq)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
}

#[derive(Default, Debug, PartialEq)]
pub struct Column {
    pub name: String,
    pub kind: String,
    pub key: bool,
    /// Table this column points to.
    pub to: String,
    pub personal: bool,
}

#[derive(Debug, PartialEq)]
pub struct Route {
    pub method: String,
    pub path: String,
    pub note: String,
}

#[derive(Debug, PartialEq)]
pub struct Entry {
    pub version: String,
    pub date: String,
    pub changes: Vec<String>,
}

fn list(value: &str) -> Vec<String> {
    let value = value.trim().trim_matches(['[', ']']);
    value.split(',').map(|v| v.trim().trim_matches(['"', '\''])).filter(|v| !v.is_empty()).map(Into::into).collect()
}

/// Reads the parts of a compose file that the picture needs. Not a YAML parser.
pub fn services(yaml: &str) -> Vec<Service> {
    let mut out: Vec<Service> = Vec::new();
    let (mut inside, mut key) = (false, String::new());
    for line in yaml.lines() {
        let text = line.split(" #").next().unwrap_or(line).trim_end();
        let depth = text.len() - text.trim_start().len();
        let text = text.trim_start();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        if depth == 0 {
            inside = text == "services:";
        } else if inside && depth == 2 && text.ends_with(':') {
            out.push(Service { name: text.trim_end_matches(':').into(), ..Service::default() });
        } else if inside && let Some(service) = out.last_mut() {
            if depth == 4 {
                let (name, value) = text.split_once(':').unwrap_or((text, ""));
                let value = value.trim();
                key = name.into();
                match name {
                    "image" => service.image = value.trim_matches(['"', '\'']).into(),
                    "networks" => service.networks = list(value),
                    // 127.0.0.1 is only for the server itself.
                    "ports" => service.open = list(value).iter().any(|p| !p.starts_with("127.")),
                    "mem_limit" => service.memory = value.into(),
                    _ => {}
                }
            } else if depth == 6 {
                let item = text.trim_start_matches("- ").trim_matches(['"', '\'']);
                match key.as_str() {
                    "networks" => service.networks.push(item.trim_end_matches(':').into()),
                    "ports" => service.open |= !item.starts_with("127."),
                    _ => {}
                }
            }
        }
    }
    out
}

/// Services in the order a visit crosses them: the open ones first, then those they share a network with.
pub fn rows(services: Vec<Service>) -> Vec<Vec<Service>> {
    let (mut row, mut rest): (Vec<_>, Vec<_>) = services.into_iter().partition(|s| s.open);
    let mut out = Vec::new();
    while !row.is_empty() {
        let near = |s: &Service| {
            // Without named networks, compose puts every service in the same one.
            row.iter().any(|r| r.networks.is_empty() && s.networks.is_empty())
                || row.iter().any(|r| r.networks.iter().any(|n| s.networks.contains(n)))
        };
        let (next, far) = rest.into_iter().partition(near);
        out.push(row);
        (row, rest) = (next, far);
    }
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

pub fn tables(sql: &str) -> Vec<Table> {
    let mut out: Vec<Table> = Vec::new();
    let mut open = false;
    for line in sql.lines() {
        let text = line.split("--").next().unwrap_or("").trim();
        let lower = text.to_lowercase();
        if let Some(rest) = lower.strip_prefix("create table ") {
            let name = rest.trim_start_matches("if not exists ").split([' ', '(']).next().unwrap_or("");
            out.push(Table { name: name.trim_matches('"').into(), ..Table::default() });
            open = !text.ends_with(';');
        } else if open && text.starts_with(')') {
            open = false;
        } else if open && let Some(table) = out.last_mut() {
            let mut words = lower.split_whitespace();
            let (Some(name), Some(kind)) = (words.next(), words.next()) else { continue };
            if name == "primary" {
                for key in lower.split(['(', ')']).nth(1).unwrap_or("").split(',') {
                    table.columns.iter_mut().filter(|c| c.name == key.trim()).for_each(|c| c.key = true);
                }
            }
            if ["primary", "constraint", "unique", "check", "foreign", "exclude"].contains(&name) {
                continue;
            }
            let to =
                lower.split_once(" references ").map_or("", |(_, r)| r.split([' ', ',', '(']).next().unwrap_or(""));
            table.columns.push(Column {
                name: name.trim_matches('"').into(),
                kind: kind.trim_end_matches(',').into(),
                key: lower.contains("primary key"),
                to: to.into(),
                personal: false,
            });
        }
    }
    for table in &mut out {
        // A name is personal beside a phone or an email; the name of a service is not.
        let contact = |c: &Column| ["phone", "email", "address", "birthday"].contains(&c.name.as_str());
        if table.columns.iter().any(contact) {
            table.columns.iter_mut().for_each(|c| c.personal = contact(c) || c.name.contains("name"));
        }
    }
    out
}

/// Text of the first string after `at`, whatever its quotes.
fn quoted(text: &str) -> Option<&str> {
    let quote = text.chars().next().filter(|c| ['\'', '"', '`'].contains(c))?;
    text[1..].split_once(quote).map(|(inside, _)| inside)
}

/// `app.get('/path'`, with the comment written just above as its explanation.
pub fn routes(code: &str) -> Vec<Route> {
    let mut note = String::new();
    let mut out = Vec::new();
    for line in code.lines() {
        let line = line.trim();
        if let Some(comment) = line.strip_prefix("// ") {
            note = if note.is_empty() { comment.into() } else { format!("{note} {comment}") };
            continue;
        }
        for method in ["get", "post", "put", "patch", "delete"] {
            let Some((_, rest)) = line.split_once(&format!(".{method}(")) else { continue };
            // Only what starts a handler: a wildcard is a rule for others, and `headers.get('x')` is not a route.
            if let Some(path) = quoted(rest).filter(|p| p.starts_with('/') && !p.contains('*')) {
                out.push(Route { method: method.to_uppercase(), path: path.into(), note: std::mem::take(&mut note) });
            }
        }
        note.clear();
    }
    out
}

/// Names of the tests: each one is a promise that the machine checks.
pub fn tests(code: &str) -> Vec<String> {
    code.lines()
        .map(str::trim_start)
        .filter_map(|l| l.strip_prefix("test(").or_else(|| l.strip_prefix("it(")))
        .filter_map(quoted)
        .map(Into::into)
        .collect()
}

/// Names of the settings and the comment above each. Never the value.
pub fn settings(env: &str) -> Vec<(String, String)> {
    let mut note = String::new();
    let mut out = Vec::new();
    for line in env.lines().map(str::trim) {
        if let Some(comment) = line.strip_prefix('#') {
            note = comment.trim().into();
        } else if let Some((name, _)) = line.split_once('=') {
            out.push((name.trim().into(), std::mem::take(&mut note)));
        } else {
            note.clear();
        }
    }
    out
}

/// `## 1.2.0 - 2026-12-30` and the list below it, newest first.
pub fn changelog(text: &str) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            let Some((version, date)) = title.split_once(" - ") else { continue };
            let version = version.trim().trim_matches(['[', ']']).into();
            out.push(Entry { version, date: date.trim().into(), changes: Vec::new() });
        } else if let Some(entry) = out.last_mut() {
            if let Some(change) = line.strip_prefix("- ") {
                entry.changes.push(change.trim().into());
            } else if line.starts_with("  ")
                && let Some(last) = entry.changes.last_mut()
            {
                last.push(' ');
                last.push_str(line.trim());
            }
        }
    }
    out
}

/// Files with one of these endings under the project, without what other people wrote.
pub fn files(root: &Path, endings: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut open = vec![root.to_path_buf()];
    while let Some(dir) = open.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let (path, name) = (entry.path(), entry.file_name().to_string_lossy().into_owned());
            if path.is_dir() {
                if !name.starts_with('.') && !crate::map::SKIP.contains(&name.as_str()) {
                    open.push(path);
                }
            } else if endings.iter().any(|e| name.ends_with(e)) {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_compose_file_becomes_a_route_from_the_visitor_to_the_data() {
        let yaml = "services:\n  db:\n    image: postgres:18\n    networks: [data]\n    mem_limit: 2g\n  web:\n    image: caddy:2\n    ports: [\"443:443\"]\n    networks: [front]\n  api:\n    build: .\n    ports:\n      - 127.0.0.1:3000:3000\n    networks: [front, data]\nnetworks:\n  data: { internal: true }\n";
        let rows = rows(services(yaml));
        let names: Vec<Vec<&str>> = rows.iter().map(|r| r.iter().map(|s| s.name.as_str()).collect()).collect();
        assert_eq!(names, [["web"], ["api"], ["db"]]);
        assert!(rows[1][0].image.is_empty() && rows[2][0].memory == "2g");
    }

    #[test]
    fn tables_show_keys_links_and_personal_data() {
        let sql = "CREATE TABLE service (\n  id int PRIMARY KEY,\n  name text NOT NULL -- what it is\n);\nCREATE TABLE booking (\n  id uuid,\n  service_id int NOT NULL REFERENCES service,\n  name text,\n  phone text,\n  PRIMARY KEY (id)\n);";
        let tables = tables(sql);
        assert_eq!(tables.len(), 2);
        assert!(tables[0].columns[0].key && !tables[0].columns[1].personal);
        assert!(tables[1].columns[0].key && tables[1].columns[2].personal);
        assert_eq!(tables[1].columns[1].to, "service");
    }

    #[test]
    fn routes_carry_the_comment_above_them() {
        let code = "// Limits.\napp.get('/api/*', limit())\n\n// Free times of a day.\napp.get('/api/slots', async (c) => {\n  c.req.header.get('X')\n";
        let slots = Route { method: "GET".into(), path: "/api/slots".into(), note: "Free times of a day.".into() };
        assert_eq!(routes(code), [slots]);
    }

    #[test]
    fn settings_never_show_their_value() {
        assert_eq!(
            settings("# For the mail\nSMTP=secret\nZONE=x"),
            [("SMTP".into(), "For the mail".into()), ("ZONE".into(), String::new())]
        );
    }

    #[test]
    fn versions_are_read_from_the_changelog() {
        let log = changelog(
            "# Changelog\n\n## 1.1.0 - 2026-12-30\n\n- New price list\n  for colour\n- Fix\n\n## 1.0.0 - 2026-12-01\n- First\n",
        );
        assert_eq!((log.len(), log[0].changes[0].as_str()), (2, "New price list for colour"));
        assert_eq!(log[1].date, "2026-12-01");
    }
}
