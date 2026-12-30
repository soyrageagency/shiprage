//! Markdown and JSON output.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::model::{Area, Finding, SiteReport, Status};

pub fn json(r: &SiteReport) -> String {
    serde_json::to_string_pretty(r).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"))
}

pub fn markdown(r: &SiteReport) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# shiprage report: {}\n", r.url);
    let _ = writeln!(
        s,
        "**Score {}/100** · {} page(s) · {} · shiprage {}\n",
        r.score, r.pages_audited, r.generated_at, r.version
    );

    // Everything that failed, site-wide and on any page, de-duplicated by rule.
    let mut fails: BTreeMap<&str, (usize, &Finding)> = BTreeMap::new();
    for f in r.site.iter().chain(r.pages.iter().flat_map(|p| p.findings.iter())).filter(|f| f.status == Status::Fail) {
        fails.entry(f.id).or_insert((0, f)).0 += 1;
    }
    if !fails.is_empty() {
        let _ = writeln!(s, "## Fix first\n");
        for (n, f) in fails.values() {
            let pages = if *n > 1 { format!(" ({n} pages)") } else { String::new() };
            let _ = writeln!(s, "- **{}**: {}{}", f.area.title(), f.message, pages);
        }
        s.push('\n');
    }

    if !r.site.is_empty() {
        let _ = writeln!(s, "## Site\n");
        table(&mut s, &r.site);
    }

    if r.pages.len() == 1 {
        let p = &r.pages[0];
        let mut areas: BTreeMap<Area, Vec<Finding>> = BTreeMap::new();
        for f in &p.findings {
            areas.entry(f.area).or_default().push(f.clone());
        }
        for (area, fs) in areas {
            let _ = writeln!(s, "## {}\n", area.title());
            table(&mut s, &fs);
        }
    } else {
        let _ = writeln!(s, "## Pages\n\n| Score | Status | Page | Fails | Warnings |\n|---:|---:|---|---:|---:|");
        let mut pages: Vec<_> = r.pages.iter().collect();
        pages.sort_by_key(|p| p.score);
        for p in pages {
            let n = |st| p.findings.iter().filter(|f| f.status == st).count();
            let _ =
                writeln!(s, "| {} | {} | {} | {} | {} |", p.score, p.status, p.url, n(Status::Fail), n(Status::Warn));
        }
        s.push('\n');

        // Warnings aggregated across pages: one line per rule, with the count.
        let mut warns: BTreeMap<&str, (usize, &Finding)> = BTreeMap::new();
        for f in r.pages.iter().flat_map(|p| p.findings.iter()).filter(|f| f.status == Status::Warn) {
            warns.entry(f.id).or_insert((0, f)).0 += 1;
        }
        if !warns.is_empty() {
            let _ = writeln!(s, "## Warnings across pages\n\n| Area | Rule | Pages | Example |\n|---|---|---:|---|");
            for (id, (n, f)) in warns {
                let _ = writeln!(s, "| {} | {} | {} | {} |", f.area.title(), id, n, esc(&f.message));
            }
            s.push('\n');
        }
    }

    let _ = writeln!(s, "---\n\n{} [{}]({})", r.sponsor.message, r.sponsor.name, r.sponsor.url);
    s
}

fn table(s: &mut String, fs: &[Finding]) {
    let _ = writeln!(s, "| | Rule | Result |\n|---|---|---|");
    let mut sorted = fs.to_vec();
    sorted.sort_by_key(|f| f.status);
    for f in sorted {
        let _ = writeln!(s, "| {} | {} | {} |", f.status.label(), f.id, esc(&f.message));
    }
    s.push('\n');
}

fn esc(m: &str) -> String {
    m.replace('|', "\\|").replace('\n', " ")
}
