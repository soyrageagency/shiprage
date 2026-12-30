//! Prints a designed HTML manual to PDF with the browser already on the machine.
//! Text stays selectable and artwork stays vector, which a raster page cannot offer.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

const TIMEOUT: Duration = Duration::from_secs(90);

/// Chrome, Edge or Chromium. `SHIPRAGE_BROWSER` wins over the usual locations.
pub(crate) fn browser() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("SHIPRAGE_BROWSER") {
        return Some(PathBuf::from(p));
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for base in ["ProgramFiles", "ProgramFiles(x86)", "LocalAppData"] {
            if let Some(dir) = std::env::var_os(base).map(PathBuf::from) {
                candidates.push(dir.join(r"Google\Chrome\Application\chrome.exe"));
                candidates.push(dir.join(r"Microsoft\Edge\Application\msedge.exe"));
            }
        }
    } else if cfg!(target_os = "macos") {
        for app in ["Google Chrome", "Microsoft Edge", "Chromium", "Brave Browser"] {
            candidates.push(format!("/Applications/{app}.app/Contents/MacOS/{app}").into());
        }
    } else if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for name in ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "microsoft-edge"] {
                candidates.push(dir.join(name));
            }
        }
    }
    candidates.into_iter().find(|p| p.is_file())
}

/// Page size comes from the `@page` rule of the document. `files` lets the page read its neighbours, such as
/// the fonts of a manual; a page made from the text of a project does not need it.
pub fn html_to_pdf(html: &Path, files: bool) -> Result<Vec<u8>> {
    let page = std::fs::canonicalize(html).with_context(|| format!("cannot read {}", html.display()))?;
    let url = url::Url::from_file_path(plain(&page)).ok().context("the manual path cannot be opened as a file URL")?;
    let Some(exe) = browser() else {
        bail!("the manual needs Chrome, Edge or Chromium to print. Install one, or set SHIPRAGE_BROWSER to its path");
    };

    // A private profile: the user's own browser may be open and would swallow the job.
    let tmp = std::env::temp_dir().join(format!("shiprage-print-{}", std::process::id()));
    std::fs::create_dir_all(&tmp)?;
    let out = tmp.join("manual.pdf");
    let result = print(&exe, url.as_str(), &tmp, &out, files);
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

fn print(exe: &Path, url: &str, profile: &Path, out: &Path, files: bool) -> Result<Vec<u8>> {
    let mut child = Command::new(exe)
        .args(["--headless=new", "--disable-gpu", "--no-first-run", "--disable-extensions", "--no-pdf-header-footer"])
        .args(files.then_some("--allow-file-access-from-files"))
        .arg(format!("--user-data-dir={}", profile.join("profile").display()))
        .arg(format!("--print-to-pdf={}", out.display()))
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("cannot start {}", exe.display()))?;

    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if started.elapsed() > TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            bail!("{} did not finish printing the manual in {} s", exe.display(), TIMEOUT.as_secs());
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let pdf = std::fs::read(out).unwrap_or_default();
    if !pdf.starts_with(b"%PDF") {
        bail!("{} exited with {status} and wrote no PDF", exe.display());
    }
    Ok(pdf)
}

/// Windows canonical paths carry a `\\?\` prefix that file URLs reject.
pub(crate) fn plain(p: &Path) -> PathBuf {
    match p.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(s) if !s.starts_with("UNC") => PathBuf::from(s),
        _ => p.to_path_buf(),
    }
}

/// Pages in a PDF, from the largest `/Count` of its page tree. 0 when the tree is compressed.
pub fn page_count(pdf: &[u8]) -> usize {
    let key = b"/Count ";
    pdf.windows(key.len())
        .enumerate()
        .filter(|(_, w)| *w == key)
        .filter_map(|(i, _)| {
            let digits: String =
                pdf[i + key.len()..].iter().take_while(|b| b.is_ascii_digit()).map(|b| *b as char).collect();
            digits.parse().ok()
        })
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_pages_from_the_root_of_the_tree() {
        let pdf = b"%PDF-1.4 << /Type /Pages /Count 8 >> << /Type /Pages /Count 26 /Kids [] >>";
        assert_eq!(page_count(pdf), 26);
        assert_eq!(page_count(b"%PDF-1.7 compressed"), 0);
    }

    #[test]
    fn strips_the_windows_verbatim_prefix() {
        assert_eq!(plain(Path::new(r"\\?\D:\brand\manual.html")), PathBuf::from(r"D:\brand\manual.html"));
        assert_eq!(plain(Path::new("/brand/manual.html")), PathBuf::from("/brand/manual.html"));
    }
}
