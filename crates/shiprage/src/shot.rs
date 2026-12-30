//! Screenshots of a running site at the width of a real device.
//!
//! `chrome --screenshot --window-size=390` lies on Windows: a window cannot be that narrow, so
//! the page is laid out wider and then cropped. Device emulation needs the DevTools protocol,
//! which is JSON over a local WebSocket. One client, one server, one machine: that is little
//! enough to speak it here without another dependency.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use base64::Engine;
use serde_json::{Value, json};
use url::Url;

use crate::pack::print::{browser, plain};

const TIMEOUT: Duration = Duration::from_secs(45);
/// WebP cannot store a side longer than this.
const MAX_SIDE: f64 = 16_383.0;

/// Walks down the page so lazy images load, then returns to the top.
const SETTLE: &str = "(async () => {
  const wait = ms => new Promise(r => setTimeout(r, ms));
  for (let y = 0, n = 0; y < document.documentElement.scrollHeight && n < 60; y += innerHeight, n++) { scrollTo(0, y); await wait(60) }
  scrollTo(0, 0);
  await Promise.race([Promise.all([document.fonts.ready, ...[...document.images].map(i => i.decode().catch(() => {}))]), wait(6000)]);
  await wait(500);
})()";

pub struct Options {
    pub widths: Vec<u32>,
    /// The whole page instead of the first screen.
    pub full: bool,
    pub scale: f64,
    /// CSS selector of things to leave out, such as a cookie notice.
    pub hide: Option<String>,
    pub out: PathBuf,
}

/// A web address, or a local HTML file.
pub fn target(input: &str) -> Result<Url> {
    let path = Path::new(input);
    if path.is_file() {
        return Url::from_file_path(plain(&std::fs::canonicalize(path)?))
            .ok()
            .context("cannot open that file as a URL");
    }
    // Development servers rarely speak HTTPS.
    let local = ["localhost", "127.0.0.1"].iter().any(|h| input.starts_with(h));
    if local { Ok(Url::parse(&format!("http://{input}"))?) } else { crate::parse_target(input) }
}

pub fn run(urls: &[Url], opt: &Options) -> Result<Vec<PathBuf>> {
    let Some(exe) = browser() else {
        bail!("screenshots need Chrome, Edge or Chromium. Install one, or set SHIPRAGE_BROWSER to its path");
    };
    std::fs::create_dir_all(&opt.out)?;
    let mut chrome = Browser::start(&exe)?;
    let mut files = Vec::new();
    for url in urls {
        for &width in &opt.widths {
            let image = chrome.shoot(url, width, opt).with_context(|| format!("{url} at {width} px"))?;
            let file = opt.out.join(format!("{}-{width}.webp", slug(url)));
            std::fs::write(&file, image)?;
            files.push(file);
        }
    }
    Ok(files)
}

pub(crate) fn slug(url: &Url) -> String {
    let path = if url.scheme() == "file" {
        url.path_segments().and_then(|mut s| s.next_back()).unwrap_or("page").trim_end_matches(".html").to_string()
    } else {
        format!("{}{}", url.host_str().unwrap_or("page").trim_start_matches("www."), url.path())
    };
    let words = path.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty());
    words.collect::<Vec<_>>().join("-").to_lowercase()
}

pub(crate) struct Browser {
    child: Child,
    profile: PathBuf,
    socket: Socket,
    next_id: u64,
    /// Traffic seen so far, once a tab has `Network` enabled.
    pub bytes: f64,
    pub requests: u32,
}

pub(crate) struct Tab {
    id: Value,
    pub session: String,
}

impl Browser {
    pub fn start(exe: &Path) -> Result<Self> {
        let profile = std::env::temp_dir().join(format!("shiprage-shot-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&profile);
        std::fs::create_dir_all(&profile)?;
        let mut child = Command::new(exe)
            .args(["--headless=new", "--remote-debugging-port=0", "--no-first-run", "--disable-extensions"])
            .args(["--hide-scrollbars", "--mute-audio"])
            // The container is the sandbox, and Chromium cannot make its own inside it.
            .args(std::env::var_os("SHIPRAGE_CONTAINER").map(|_| "--no-sandbox"))
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg("about:blank")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("cannot start {}", exe.display()))?;
        match connect(&profile) {
            Ok(socket) => Ok(Self { child, profile, socket, next_id: 0, bytes: 0.0, requests: 0 }),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_dir_all(&profile);
                Err(e)
            }
        }
    }

    pub fn call(&mut self, session: Option<&str>, method: &str, params: Value) -> Result<Value> {
        self.next_id += 1;
        let id = self.next_id;
        let mut message = json!({ "id": id, "method": method, "params": params });
        if let Some(s) = session {
            message["sessionId"] = s.into();
        }
        self.socket.send(&message.to_string())?;
        let mut reply = self.wait(|m| m["id"] == id).with_context(|| format!("no reply to {method}"))?;
        if let Some(e) = reply["error"]["message"].as_str() {
            bail!("{method}: {e}");
        }
        Ok(reply["result"].take())
    }

    fn wait(&mut self, wanted: impl Fn(&Value) -> bool) -> Result<Value> {
        let started = Instant::now();
        while started.elapsed() < TIMEOUT {
            let message: Value = serde_json::from_slice(&self.socket.receive()?)?;
            if message["method"] == "Network.loadingFinished" {
                self.bytes += message["params"]["encodedDataLength"].as_f64().unwrap_or(0.0);
                self.requests += 1;
            }
            if wanted(&message) {
                return Ok(message);
            }
        }
        bail!("the browser took more than {} s", TIMEOUT.as_secs())
    }

    pub fn open(&mut self) -> Result<Tab> {
        let id = self.call(None, "Target.createTarget", json!({ "url": "about:blank" }))?["targetId"].take();
        let attached = self.call(None, "Target.attachToTarget", json!({ "targetId": id, "flatten": true }))?;
        Ok(Tab { id, session: attached["sessionId"].as_str().context("no session")?.to_string() })
    }

    pub fn go(&mut self, tab: &Tab, url: &Url) -> Result<()> {
        let went = self.call(Some(&tab.session), "Page.navigate", json!({ "url": url.as_str() }))?;
        if let Some(e) = went["errorText"].as_str() {
            bail!("{e}");
        }
        self.wait(|m| m["method"] == "Page.loadEventFired" && m["sessionId"] == tab.session.as_str())?;
        Ok(())
    }

    pub fn eval(&mut self, tab: &Tab, expression: &str) -> Result<Value> {
        let params = json!({ "expression": expression, "awaitPromise": true, "returnByValue": true });
        let mut done = self.call(Some(&tab.session), "Runtime.evaluate", params)?;
        if let Some(e) = done["exceptionDetails"]["exception"]["description"].as_str() {
            bail!("{}", e.lines().next().unwrap_or(e));
        }
        Ok(done["result"]["value"].take())
    }

    pub fn hide(&mut self, tab: &Tab, selector: &str) -> Result<()> {
        let expression = format!(
            "document.querySelectorAll({}).forEach(e => e.style.setProperty('display', 'none', 'important'))",
            json!(selector)
        );
        self.eval(tab, &expression).with_context(|| format!("--hide: `{selector}` is not a valid CSS selector"))?;
        Ok(())
    }

    pub fn capture(&mut self, tab: &Tab, params: Value) -> Result<Vec<u8>> {
        let image = self.call(Some(&tab.session), "Page.captureScreenshot", params)?;
        let data = image["data"].as_str().context("the browser returned no image")?;
        Ok(base64::engine::general_purpose::STANDARD.decode(data)?)
    }

    fn shoot(&mut self, url: &Url, width: u32, opt: &Options) -> Result<Vec<u8>> {
        let tab = self.open()?;
        let s = Some(tab.session.as_str());
        let mobile = width < 768;
        let height = if mobile { 844 } else { width * 10 / 16 };
        self.call(s, "Page.enable", json!({}))?;
        let metrics = json!({ "width": width, "height": height, "deviceScaleFactor": opt.scale, "mobile": mobile });
        self.call(s, "Emulation.setDeviceMetricsOverride", metrics)?;
        // Content that fades in on scroll must already be there.
        let calm = json!({ "features": [{ "name": "prefers-reduced-motion", "value": "reduce" }] });
        self.call(s, "Emulation.setEmulatedMedia", calm)?;
        self.go(&tab, url)?;
        self.eval(&tab, SETTLE)?;
        if let Some(selector) = &opt.hide {
            self.hide(&tab, selector)?;
        }

        let mut shot = json!({ "format": "webp", "quality": 86 });
        if opt.full {
            let page = self.call(s, "Page.getLayoutMetrics", json!({}))?;
            let tall = page["cssContentSize"]["height"].as_f64().unwrap_or(height.into()).min(MAX_SIDE / opt.scale);
            shot["captureBeyondViewport"] = true.into();
            shot["clip"] = json!({ "x": 0, "y": 0, "width": width, "height": tall.floor(), "scale": 1 });
        }
        let image = self.capture(&tab, shot)?;
        self.call(None, "Target.closeTarget", json!({ "targetId": tab.id }))?;
        Ok(image)
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        // Asking first lets the helper processes go too, and frees the profile folder.
        let _ = self.socket.send(r#"{"id":0,"method":"Browser.close"}"#);
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(5) && matches!(self.child.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        for _ in 0..20 {
            if std::fs::remove_dir_all(&self.profile).is_ok() || !self.profile.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// Chrome writes the port it chose, and the path to connect to, inside its profile.
fn connect(profile: &Path) -> Result<Socket> {
    let started = Instant::now();
    while started.elapsed() < TIMEOUT {
        let text = std::fs::read_to_string(profile.join("DevToolsActivePort")).unwrap_or_default();
        if let Some((port, path)) = text.split_once('\n')
            && !path.trim().is_empty()
        {
            return Socket::open(port.trim().parse()?, path.trim());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    bail!("the browser did not open its DevTools port")
}

/// The client half of RFC 6455 that a trusted local server needs.
struct Socket(TcpStream);

impl Socket {
    fn open(port: u16, path: &str) -> Result<Self> {
        let mut stream = TcpStream::connect(("127.0.0.1", port))?;
        stream.set_read_timeout(Some(TIMEOUT))?;
        stream.set_nodelay(true)?;
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Key: c2hpcHJhZ2Utc2hvdC0wMQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
        )?;
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            let mut byte = [0];
            stream.read_exact(&mut byte)?;
            head.push(byte[0]);
        }
        if !head.starts_with(b"HTTP/1.1 101") {
            bail!("the browser refused the DevTools connection");
        }
        Ok(Self(stream))
    }

    fn send(&mut self, text: &str) -> Result<()> {
        Ok(self.0.write_all(&frame(0x1, text.as_bytes()))?)
    }

    fn receive(&mut self) -> Result<Vec<u8>> {
        let mut message = Vec::new();
        loop {
            let (last, opcode, mut payload) = read_frame(&mut self.0)?;
            match opcode {
                0x0..=0x2 => {
                    message.append(&mut payload);
                    if last {
                        return Ok(message);
                    }
                }
                0x8 => bail!("the browser closed the connection"),
                0x9 => self.0.write_all(&frame(0xA, &payload))?,
                _ => {}
            }
        }
    }
}

/// Clients must mask. An all-zero mask is valid and leaves the payload as it is.
fn frame(opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0x80 | opcode];
    match payload.len() {
        n @ 0..=125 => out.push(0x80 | n as u8),
        n @ 126..=0xFFFF => {
            out.push(0x80 | 126);
            out.extend((n as u16).to_be_bytes());
        }
        n => {
            out.push(0x80 | 127);
            out.extend((n as u64).to_be_bytes());
        }
    }
    out.extend([0; 4]);
    out.extend(payload);
    out
}

fn read_frame(from: &mut impl Read) -> Result<(bool, u8, Vec<u8>)> {
    let mut head = [0; 2];
    from.read_exact(&mut head)?;
    let size = match head[1] & 0x7F {
        126 => {
            let mut n = [0; 2];
            from.read_exact(&mut n)?;
            u16::from_be_bytes(n).into()
        }
        127 => {
            let mut n = [0; 8];
            from.read_exact(&mut n)?;
            u64::from_be_bytes(n)
        }
        n => n.into(),
    };
    let mut payload = Vec::new();
    if from.take(size).read_to_end(&mut payload)? as u64 != size {
        bail!("the browser closed the connection");
    }
    Ok((head[0] & 0x80 != 0, head[0] & 0x0F, payload))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_of_every_length_class_carry_their_size() {
        for (n, header) in [(5, 2), (126, 4), (70_000, 10)] {
            let bytes = frame(0x1, &vec![b'a'; n]);
            assert_eq!(bytes.len(), header + 4 + n);
        }
    }

    #[test]
    fn reads_server_frames() {
        let mut long = vec![0x01, 126, 0x01, 0x00];
        long.extend([b'x'; 256]);
        let (last, opcode, payload) = read_frame(&mut long.as_slice()).unwrap();
        assert_eq!((last, opcode, payload.len()), (false, 1, 256));
        assert!(read_frame(&mut [0x81, 9, b'a'].as_slice()).is_err());
    }

    #[test]
    fn names_files_after_the_page() {
        let name = |u: &str| slug(&Url::parse(u).unwrap());
        assert_eq!(name("https://www.example.com/"), "example-com");
        assert_eq!(name("https://example.com/es/precios"), "example-com-es-precios");
        assert_eq!(name("file:///D:/work/index.html"), "index");
    }

    #[test]
    fn development_servers_open_over_http() {
        assert_eq!(target("localhost:4321/es").unwrap().as_str(), "http://localhost:4321/es");
        assert_eq!(target("example.com").unwrap().as_str(), "https://example.com/");
    }
}
