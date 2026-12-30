//! The maker's mark in a site: a message in the browser console saying who made it, for whom and
//! when. The text travels encoded with a different key in each project, so it survives bundling and
//! cannot be found by searching for a name. A copy of the site carries the mark of the original.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use futures::future::join_all;
use url::Url;

const SCRIPT: &str = "(() => {
  const b = Uint8Array.from(atob('{data}'), c => c.charCodeAt(0))
  const t = b.slice(4, -4).map((c, i) => c ^ b[i % 4] ^ (i * 29))
  console.log('%c%s', 'font:12px/1.15 ui-monospace,Menlo,Consolas,monospace', new TextDecoder().decode(t))
})()
";

/// Marks the pages and, when there is a backend, its container and database. Returns the files it touched.
pub fn write(root: &Path, name: &str, kind: &str) -> Result<Vec<PathBuf>> {
    let mut touched = Vec::new();
    let record =
        format!("{}|shiprage {}|{name}|{kind}|{}", crate::table('n'), env!("CARGO_PKG_VERSION"), crate::today());
    backend(root, &encode(&record), 0, &mut touched)?;
    if touched.is_empty() || root.join("src/layouts").is_dir() || !files(root, "html")?.is_empty() {
        touched.extend(pages(root, name, kind)?);
    }
    Ok(touched)
}

/// A label in the image, a field in the compose file and a comment in the database. None of them changes how
/// anything runs. A file that already has a mark keeps it: the first date is the useful one.
fn backend(dir: &Path, record: &str, depth: usize, touched: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir).with_context(|| format!("cannot open {}", dir.display()))? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if path.is_dir() {
            if depth < 3 && !name.starts_with('.') && !["node_modules", "dist", "target"].contains(&name.as_str()) {
                backend(&path, record, depth + 1, touched)?;
            }
            continue;
        }
        let line = match name.as_str() {
            "Dockerfile" => format!("LABEL build.record=\"{record}\"\n"),
            "compose.yml" | "compose.yaml" | "docker-compose.yml" => format!("x-build-record: \"{record}\"\n"),
            "schema.sql" => format!("COMMENT ON SCHEMA public IS 'Build record: {record}';\n"),
            _ => continue,
        };
        let text = std::fs::read_to_string(&path)?;
        if marks(&text).is_empty() {
            std::fs::write(&path, format!("{}\n\n{line}", text.trim_end()))?;
        }
        touched.push(path);
    }
    Ok(())
}

/// Writes the script and loads it from the page.
fn pages(root: &Path, name: &str, kind: &str) -> Result<Vec<PathBuf>> {
    let text = format!("{}\n  {name} · {kind} · {}\n", crate::table('a'), crate::today());
    let script = SCRIPT.replace("{data}", &encode(&text));
    let astro = root.join("src/layouts");
    let (file, pages, tag) = if astro.is_dir() {
        let pages = files(&astro, "astro")?;
        (root.join("src/scripts/origin.js"), pages, "<script>import '../scripts/origin.js'</script>")
    } else {
        (root.join("origin.js"), files(root, "html")?, "<script src=\"origin.js\" defer></script>")
    };
    std::fs::create_dir_all(file.parent().unwrap_or(root))?;
    std::fs::write(&file, script)?;
    let mut touched = vec![file];
    let mut loaded = false;
    for page in pages {
        let html = std::fs::read_to_string(&page)?;
        if html.contains("origin.js") {
            loaded = true;
        } else if let Some(at) = html.rfind("</body>") {
            let line = html[..at].rfind('\n').map_or(0, |n| n + 1);
            let indent: String = html[line..at].chars().take_while(|c| c.is_whitespace()).collect();
            std::fs::write(&page, format!("{}{indent}  {tag}\n{}", &html[..line], &html[line..]))?;
            touched.push(page);
            loaded = true;
        }
    }
    if !loaded {
        bail!(
            "wrote {}, but found no page with </body> to load it from. Import it in the base layout",
            touched[0].display()
        );
    }
    Ok(touched)
}

fn files(dir: &Path, extension: &str) -> Result<Vec<PathBuf>> {
    let all = std::fs::read_dir(dir).with_context(|| format!("cannot open {}", dir.display()))?;
    Ok(all.filter_map(|e| Some(e.ok()?.path())).filter(|p| p.extension().is_some_and(|e| e == extension)).collect())
}

/// Finds marks in a file, a folder or a published site.
pub async fn find(target: &str) -> Result<Vec<String>> {
    let path = Path::new(target);
    let mut texts = Vec::new();
    if path.exists() {
        gather(path, &mut texts)?;
    } else {
        let client = crate::fetch::client(Duration::from_secs(20))?;
        let page = crate::shot::target(target)?;
        let html = crate::fetch::body(client.get(page.clone()).send().await?.error_for_status()?).await?;
        let scripts = sources(&html).filter_map(|s| page.join(s).ok()).filter(|u| u.host_str() == page.host_str());
        let bodies = join_all(scripts.map(|u: Url| {
            let client = &client;
            async move { crate::fetch::body(client.get(u).send().await.ok()?).await.ok() }
        }))
        .await;
        texts.push(html);
        texts.extend(bodies.into_iter().flatten());
    }
    let mut marks: Vec<String> = texts.iter().flat_map(|t| marks(t)).collect();
    marks.sort();
    marks.dedup();
    Ok(marks)
}

fn gather(path: &Path, out: &mut Vec<String>) -> Result<()> {
    if path.is_dir() {
        if path.file_name().is_some_and(|n| n == "node_modules" || n == ".git") {
            return Ok(());
        }
        for entry in std::fs::read_dir(path)? {
            gather(&entry?.path(), out)?;
        }
    } else if path.file_name().is_some_and(|n| n == "Dockerfile")
        || path.extension().is_some_and(|e| ["js", "mjs", "html", "sql", "yml", "yaml"].iter().any(|x| e == *x))
    {
        out.push(String::from_utf8_lossy(&std::fs::read(path)?).into_owned());
    }
    Ok(())
}

/// Values of `src` and of `href` for preloaded modules.
fn sources(html: &str) -> impl Iterator<Item = &str> {
    html.split(['"', '\'']).filter(|s| s.split('?').next().is_some_and(|p| p.ends_with(".js") || p.ends_with(".mjs")))
}

fn marks(text: &str) -> Vec<String> {
    let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=');
    text.split(|c| !word(c)).filter(|s| s.len() > 60).filter_map(decode).collect()
}

fn encode(text: &str) -> String {
    let salt = sum(text.as_bytes()).to_le_bytes();
    let mut out = salt.to_vec();
    out.extend(text.bytes().enumerate().map(|(i, c)| c ^ salt[i % 4] ^ (i as u32 * 29) as u8));
    // Bound to the encoded bytes, so a random long string is never taken for a mark.
    out.extend(sum(&out).to_le_bytes());
    STANDARD.encode(out)
}

fn decode(data: &str) -> Option<String> {
    let bytes = STANDARD.decode(data).ok()?;
    let (body, check) = bytes.split_at_checked(bytes.len().checked_sub(4)?)?;
    if sum(body).to_le_bytes() != check {
        return None;
    }
    let (salt, text) = body.split_at_checked(4)?;
    String::from_utf8(text.iter().enumerate().map(|(i, c)| c ^ salt[i % 4] ^ (i as u32 * 29) as u8).collect()).ok()
}

/// FNV-1a.
fn sum(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811c_9dc5, |h, b| (h ^ u32::from(*b)).wrapping_mul(0x0100_0193))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_survive_a_bundler_and_nothing_else_looks_like_one() {
        let text = format!("{}\n  Peluquería Lola · demo · 2026-05-03\n", crate::table('a'));
        let bundled = format!("!function(){{var a=atob(\"{}\");x(a)}}();", encode(&text));
        assert_eq!(marks(&bundled), [text]);
        assert!(marks(&"QUJD".repeat(100)).is_empty());
    }

    #[test]
    fn marks_a_backend_once_in_every_place() {
        let root = std::env::temp_dir().join(format!("shiprage-test-sign-api-{}", std::process::id()));
        std::fs::create_dir_all(root.join("deploy")).unwrap();
        std::fs::write(root.join("schema.sql"), "CREATE TABLE a (b int);\n").unwrap();
        std::fs::write(root.join("deploy/Dockerfile"), "FROM scratch\n").unwrap();
        std::fs::write(root.join("deploy/compose.yml"), "services: {}\n").unwrap();
        assert_eq!(write(&root, "Lola", "site").unwrap().len(), 3);
        let sql = std::fs::read_to_string(root.join("schema.sql")).unwrap();
        assert!(sql.contains("COMMENT ON SCHEMA public") && !sql.contains(&crate::table('n')));
        write(&root, "Someone else", "site").unwrap();
        assert_eq!(std::fs::read_to_string(root.join("schema.sql")).unwrap(), sql);
        let mut texts = Vec::new();
        gather(&root, &mut texts).unwrap();
        assert_eq!(texts.iter().flat_map(|t| marks(t)).filter(|m| m.contains("|Lola|site|")).count(), 3);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn loads_the_script_once() {
        let root = std::env::temp_dir().join(format!("shiprage-test-sign-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let page = root.join("index.html");
        std::fs::write(&page, "<html>\n  <body>\n    hi\n  </body>\n</html>\n").unwrap();
        assert_eq!(write(&root, "Lola", "demo").unwrap().len(), 2);
        assert_eq!(write(&root, "Lola", "site").unwrap().len(), 1);
        let html = std::fs::read_to_string(&page).unwrap();
        assert_eq!(
            html,
            "<html>\n  <body>\n    hi\n    <script src=\"origin.js\" defer></script>\n  </body>\n</html>\n"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
