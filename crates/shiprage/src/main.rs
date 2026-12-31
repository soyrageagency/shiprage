use std::io::{IsTerminal, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use anyhow::Context as _;
use clap::{Args, Parser, Subcommand};
use shiprage::agent::Agent;
use shiprage::{Config, audit, parse_target, report};

/// Toolkit for shipping client websites. Used by the shiprage Claude Code plugin.
#[derive(Parser)]
#[command(name = "shiprage", version, about, long_about = None)]
struct Cli {
    /// Without a command, the studio opens in the terminal
    #[command(subcommand)]
    command: Option<Command>,

    /// Print the board as an SVG picture, such as 100x30. For the README
    #[arg(long, hide = true, value_name = "WIDTHxHEIGHT")]
    frame: Option<String>,

    /// Folder of the clients in the picture
    #[arg(
        id = "frame_root",
        long = "root",
        hide = true,
        requires = "frame",
        default_value = "clients",
        value_name = "DIR"
    )]
    frame_root: std::path::PathBuf,
}

#[derive(Subcommand)]
enum Command {
    /// Audit a site for security, performance, SEO, accessibility and AI-search readiness
    Scan(ScanArgs),
    /// Build a client brand kit (guidelines PDF, logos, icons, colours, mockups, ZIP) from brand.json
    Pack(PackArgs),
    /// Turn SVG artwork into PNG textures with the brand's own fonts
    Raster(RasterArgs),
    /// Take real screenshots of a site at desktop and phone width
    Shot(ShotArgs),
    /// Study reference sites: captures along the scroll, typography, colour, motion and weight
    Study(StudyArgs),
    /// Keep several clients in order: folder, stage, memory and demo approval for each
    Client(ClientArgs),
    /// Write or refresh PROJECT.md, the technical map of a project for developers and AI agents
    Map(MapArgs),
    /// Scroll a page as a phone and find what makes iOS Safari crash or break
    Phone {
        /// Page to check: a URL, localhost:4321 or a local .html file
        url: String,
        /// Write the report to a file instead of stdout
        #[arg(short, long, value_name = "FILE")]
        out: Option<std::path::PathBuf>,
    },
    /// Put the maker's mark in the browser console of a demo or a site, or find it in a copy
    Sign(SignArgs),
    /// Work through the clients while you sleep, one Claude Code or Codex session for each
    Night(NightArgs),
    /// Temporary access to a client's server: a key that expires by itself, never a password
    Server(ServerArgs),
    /// Install shiprage on this computer and connect it to Claude Code and Codex. Run it again to repair it
    Setup {
        /// Do not ask before starting
        #[arg(short, long)]
        yes: bool,
        /// Leave PATH and the Start menu as they are
        #[arg(long)]
        no_path: bool,
    },
    /// Show what is new in the latest version and install it
    Update {
        /// Only show it
        #[arg(long, conflicts_with = "yes")]
        check: bool,
        /// Install without asking
        #[arg(short, long)]
        yes: bool,
    },
}

#[derive(Args)]
struct ServerArgs {
    #[command(subcommand)]
    action: ServerAction,

    /// Folder that holds every client
    #[arg(long, global = true, default_value = "clients", value_name = "DIR")]
    root: std::path::PathBuf,
}

#[derive(Subcommand)]
enum ServerAction {
    /// Add a temporary key to a server. Run it in your own terminal: ssh may ask for your password
    Open {
        client: String,
        /// user@host, or `local` when shiprage is installed on that server
        target: String,
        #[arg(long, default_value_t = 22, value_parser = clap::value_parser!(u16).range(1..))]
        port: u16,
        /// Hours until the server stops accepting the key
        #[arg(long, default_value_t = 8, value_parser = clap::value_parser!(u32).range(1..=72))]
        hours: u32,
        /// Your own private key for this first connection, when ssh does not find it alone
        #[arg(long, value_name = "FILE")]
        identity: Option<std::path::PathBuf>,
    },
    /// Run one command on the server. For pipes and variables: -- sh -c '...'
    Run {
        client: String,
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    /// Remove the key from the server and from this computer
    Close { client: String },
    /// Open accesses and the time each has left
    List,
}

#[derive(Args)]
struct NightArgs {
    /// Only these clients. Default: every client with work already decided
    clients: Vec<String>,

    /// Clients at the same time
    #[arg(short, long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(1..=8))]
    jobs: u8,

    /// Minutes before a session is stopped
    #[arg(long, default_value_t = 180, value_name = "MIN")]
    limit: u64,

    /// Who does the work. Default: SHIPRAGE_AGENT, or the first that is installed
    #[arg(long, value_enum)]
    agent: Option<Agent>,

    /// Claude Code permission mode
    #[arg(long, default_value = "auto", env = "SHIPRAGE_PERMISSION_MODE")]
    permission_mode: String,

    /// Codex only: let the sessions use the network, for example to install packages
    #[arg(long)]
    network: bool,

    /// Show what would be done and stop
    #[arg(long)]
    dry_run: bool,

    /// Folder that holds every client
    #[arg(long, default_value = "clients", value_name = "DIR")]
    root: std::path::PathBuf,

    /// Folder of the shiprage plugin, when it is not installed in Claude Code (Codex always uses the installed one)
    #[arg(long, env = "SHIPRAGE_PLUGIN", value_name = "DIR")]
    plugin: Option<std::path::PathBuf>,
}

#[derive(Args)]
struct SignArgs {
    /// Project folder. With --verify: a file, a folder or a published URL
    #[arg(default_value = ".")]
    target: String,

    /// Name shown in the mark. Default: the folder's name
    #[arg(long)]
    name: Option<String>,

    /// What is being signed
    #[arg(long, default_value = "site", value_parser = ["demo", "site"])]
    kind: String,

    /// Look for marks instead of writing one
    #[arg(long)]
    verify: bool,
}

#[derive(Args)]
struct ClientArgs {
    #[command(subcommand)]
    action: ClientAction,

    /// Folder that holds every client
    #[arg(long, global = true, default_value = "clients", value_name = "DIR")]
    root: std::path::PathBuf,
}

#[derive(Subcommand)]
enum ClientAction {
    /// Open a project
    New {
        name: String,
        /// Language the client reads
        #[arg(short, long, default_value = "en")]
        lang: String,
    },
    /// Every client, its stage and what comes next
    List {
        #[arg(long)]
        json: bool,
    },
    /// The record and the memory of one client
    Show { client: String },
    /// Add a line to the client's memory
    Note { client: String, text: String },
    /// Record that the client said yes to the demo
    Approve {
        client: String,
        /// Who approved
        #[arg(long)]
        by: String,
        /// Where the approval can be found
        #[arg(long)]
        how: String,
    },
    /// Move to another stage. `build` and later need an approved demo
    Stage { client: String, stage: shiprage::client::Stage },
}

#[derive(Args)]
struct MapArgs {
    /// Project folder
    #[arg(default_value = ".")]
    project: std::path::PathBuf,

    /// Change nothing; exit with an error when the document is stale or unfinished
    #[arg(long, conflicts_with = "verify")]
    check: bool,

    /// Read the build record
    #[arg(long)]
    verify: bool,

    /// Write a change in CHANGELOG.md, under the version of today
    #[arg(long, value_name = "CHANGE", conflicts_with_all = ["check", "verify", "pdf"])]
    log: Option<String>,

    /// Print the technical document (PROJECT.md, docs/security.md, docs/operations.md) as a PDF
    #[arg(long, value_name = "FILE", conflicts_with_all = ["check", "verify"])]
    pdf: Option<std::path::PathBuf>,

    /// Language of the cover and the contents page of the PDF: en, es, fr, de, it or pt
    #[arg(long, default_value = "en", requires = "pdf")]
    lang: String,

    /// Look of the PDF. Default: `document` in brand.json, or one chosen from the name of the project
    #[arg(long, value_enum, requires = "pdf")]
    style: Option<shiprage::dossier::Style>,
}

#[derive(Args)]
struct StudyArgs {
    /// Sites to study
    #[arg(required = true)]
    urls: Vec<String>,

    /// Captures along each page
    #[arg(long, default_value_t = 11, value_parser = clap::value_parser!(u32).range(2..=40))]
    screens: u32,

    /// CSS selector of things to leave out, such as a cookie notice
    #[arg(long, value_name = "SELECTOR")]
    hide: Option<String>,

    /// Output folder
    #[arg(short, long, default_value = "docs/references", value_name = "DIR")]
    out: std::path::PathBuf,
}

#[derive(Args)]
struct ShotArgs {
    /// Pages to capture: a URL, localhost:4321 or a local .html file
    #[arg(required = true)]
    urls: Vec<String>,

    /// Viewport widths in pixels. Under 768 the page is shown as on a phone
    #[arg(short, long, value_delimiter = ',', default_values_t = [1440, 390], value_parser = clap::value_parser!(u32).range(240..=3840))]
    widths: Vec<u32>,

    /// The whole page instead of the first screen
    #[arg(long)]
    full: bool,

    /// CSS selector of things to leave out, such as a cookie notice
    #[arg(long, value_name = "SELECTOR")]
    hide: Option<String>,

    /// Image pixels per CSS pixel
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(1..=3))]
    scale: u8,

    /// Output folder
    #[arg(short, long, default_value = "shots", value_name = "DIR")]
    out: std::path::PathBuf,
}

#[derive(Args)]
struct RasterArgs {
    /// SVG files or folders
    #[arg(required = true)]
    input: Vec<std::path::PathBuf>,

    /// Font files or folders used by the artwork
    #[arg(short, long, value_name = "PATH")]
    fonts: Vec<std::path::PathBuf>,

    /// Width in pixels
    #[arg(short, long, default_value_t = 2400, value_parser = clap::value_parser!(u32).range(1..=16384))]
    width: u32,

    /// Output folder. Default: next to each SVG
    #[arg(short, long, value_name = "DIR")]
    out: Option<std::path::PathBuf>,
}

#[derive(Args)]
struct PackArgs {
    /// Brand definition written by the brand-kit skill
    #[arg(default_value = "brand/brand.json")]
    brand: std::path::PathBuf,

    /// Output folder
    #[arg(short, long, default_value = "delivery", value_name = "DIR")]
    out: std::path::PathBuf,

    /// No sponsor line on stderr
    #[arg(short, long)]
    quiet: bool,
}

#[derive(Args)]
struct ScanArgs {
    /// Site or page to audit, e.g. example.com or https://example.com/pricing
    url: String,

    /// Crawl the site (same origin, seeded from sitemap.xml) instead of a single page
    #[arg(short, long)]
    crawl: bool,

    /// Maximum pages to audit when crawling
    #[arg(long, default_value_t = 50, value_name = "N")]
    max_pages: usize,

    /// Requests in flight at once when crawling
    #[arg(long, default_value_t = 8, value_name = "N")]
    concurrency: usize,

    /// Per-request timeout in seconds
    #[arg(long, default_value_t = 15, value_name = "SECS")]
    timeout: u64,

    /// Print JSON instead of Markdown
    #[arg(long)]
    json: bool,

    /// Write the report to a file instead of stdout
    #[arg(short, long, value_name = "FILE")]
    out: Option<std::path::PathBuf>,

    /// Exit with code 1 when the score is below N (for CI)
    #[arg(long, value_name = "N")]
    fail_under: Option<u8>,

    /// No progress output and no sponsor line on stderr
    #[arg(short, long)]
    quiet: bool,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Some(size) = cli.frame {
        return match shiprage::tui::frame(cli.frame_root, &size) {
            Ok(svg) => {
                println!("{svg}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("shiprage: {e:#}");
                ExitCode::from(2)
            }
        };
    }
    let Some(command) = cli.command else {
        if shiprage::setup::double_clicked() {
            return shiprage::setup::welcome().map_or(ExitCode::from(2), |()| ExitCode::SUCCESS);
        }
        if !std::io::stdout().is_terminal() {
            eprintln!("shiprage: the studio needs a terminal. See `shiprage --help` for commands");
            return ExitCode::from(2);
        }
        let plugin = std::env::var_os("SHIPRAGE_PLUGIN").map(Into::into);
        return match shiprage::tui::run("clients".into(), plugin) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("shiprage: {e:#}");
                ExitCode::from(2)
            }
        };
    };
    let result = match command {
        Command::Scan(args) => scan(args).await,
        Command::Pack(args) => pack(args),
        Command::Raster(args) => raster(args),
        Command::Shot(args) => shot(args),
        Command::Study(args) => study(args),
        Command::Client(args) => client(args),
        Command::Map(args) => map(args),
        Command::Phone { url, out } => phone(&url, out),
        Command::Sign(args) => sign(args).await,
        Command::Night(args) => night(args),
        Command::Server(args) => server(args),
        Command::Setup { yes, no_path } => {
            shiprage::setup::run(&shiprage::setup::Options { yes, no_path }).map(|()| ExitCode::SUCCESS)
        }
        Command::Update { check, yes } => update(check, yes).await,
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("shiprage: {e:#}");
            ExitCode::from(2)
        }
    }
}

async fn scan(cli: ScanArgs) -> anyhow::Result<ExitCode> {
    let cfg = Config {
        url: parse_target(&cli.url)?,
        crawl: cli.crawl,
        max_pages: cli.max_pages.max(1),
        concurrency: cli.concurrency.clamp(1, 64),
        timeout: Duration::from_secs(cli.timeout.max(1)),
    };

    let tty = std::io::stderr().is_terminal() && !cli.quiet;
    let started = Instant::now();
    let report = audit(&cfg, |n, url| {
        if tty {
            let mut e = std::io::stderr();
            let _ = write!(e, "\r\x1b[2K  [{n}/{}] {}", cfg.max_pages, truncate(url.as_str(), 70));
            let _ = e.flush();
        }
    })
    .await?;
    if tty && cfg.crawl {
        eprint!("\r\x1b[2K");
    }

    let body = if cli.json { report::json(&report) } else { report::markdown(&report) };
    match &cli.out {
        Some(path) => std::fs::write(path, &body)?,
        None => println!("{body}"),
    }

    if !cli.quiet {
        eprintln!(
            "shiprage scan: {}/100 · {} page(s) in {:.1}s{}",
            report.score,
            report.pages_audited,
            started.elapsed().as_secs_f32(),
            cli.out.as_ref().map(|p| format!(" · saved to {}", p.display())).unwrap_or_default()
        );
        eprintln!("{}", shiprage::table('c'));
    }

    Ok(match cli.fail_under {
        Some(min) if report.score < min => ExitCode::from(1),
        _ => ExitCode::SUCCESS,
    })
}

fn pack(args: PackArgs) -> anyhow::Result<ExitCode> {
    let started = Instant::now();
    let s = shiprage::pack::run(&args.brand, &args.out)?;
    for w in &s.warnings {
        eprintln!("warning: {w}");
    }
    eprintln!(
        "shiprage pack: {} files · guidelines {} pages · {} ({:.1} MB) in {:.1}s",
        s.files,
        s.pages,
        s.zip.display(),
        s.bytes as f64 / 1_048_576.0,
        started.elapsed().as_secs_f32()
    );
    eprintln!("               folder: {}", s.folder.display());
    if !args.quiet {
        eprintln!("{}", shiprage::table('c'));
    }
    Ok(ExitCode::SUCCESS)
}

fn raster(args: RasterArgs) -> anyhow::Result<ExitCode> {
    let started = Instant::now();
    let files = shiprage::pack::raster(&args.input, &args.fonts, args.width, args.out.as_deref())?;
    eprintln!("shiprage raster: {} file(s) in {:.1}s", files.len(), started.elapsed().as_secs_f32());
    Ok(ExitCode::SUCCESS)
}

fn shot(args: ShotArgs) -> anyhow::Result<ExitCode> {
    let started = Instant::now();
    let urls = args.urls.iter().map(|u| shiprage::shot::target(u)).collect::<anyhow::Result<Vec<_>>>()?;
    let opt = shiprage::shot::Options {
        widths: args.widths,
        full: args.full,
        scale: args.scale.into(),
        hide: args.hide,
        out: args.out,
    };
    let files = shiprage::shot::run(&urls, &opt)?;
    for f in &files {
        println!("{}", f.display());
    }
    eprintln!("shiprage shot: {} image(s) in {:.1}s", files.len(), started.elapsed().as_secs_f32());
    Ok(ExitCode::SUCCESS)
}

fn study(args: StudyArgs) -> anyhow::Result<ExitCode> {
    let started = Instant::now();
    let urls = args.urls.iter().map(|u| shiprage::shot::target(u)).collect::<anyhow::Result<Vec<_>>>()?;
    let opt = shiprage::study::Options { screens: args.screens, hide: args.hide, out: args.out };
    let done = shiprage::study::run(&urls, &opt)?;
    for (url, why) in &done.failed {
        eprintln!("warning: {url}: {why}");
    }
    println!("{}", done.report.display());
    eprintln!("shiprage study: {} of {} site(s) in {:.1}s", done.seen, urls.len(), started.elapsed().as_secs_f32());
    Ok(if done.seen == 0 { ExitCode::from(1) } else { ExitCode::SUCCESS })
}

fn client(args: ClientArgs) -> anyhow::Result<ExitCode> {
    let studio = shiprage::client::Studio(args.root);
    let one = |c: shiprage::client::Client| shiprage::client::board(&[c]);
    println!(
        "{}",
        match args.action {
            ClientAction::New { name, lang } => one(studio.create(&name, &lang)?),
            ClientAction::List { json: true } => serde_json::to_string_pretty(&studio.list()?)?,
            ClientAction::List { json: false } => shiprage::client::board(&studio.list()?),
            ClientAction::Show { client } => {
                let record = one(studio.get(&client)?);
                let memory = std::fs::read_to_string(studio.0.join(&client).join("docs/memory.md")).unwrap_or_default();
                format!("{record}\n\n{}", memory.trim_end())
            }
            ClientAction::Note { client, text } => {
                studio.note(&client, &text)?;
                "noted".into()
            }
            ClientAction::Approve { client, by, how } => one(studio.approve(&client, &by, &how)?),
            ClientAction::Stage { client, stage } => one(studio.stage(&client, stage)?),
        }
    );
    Ok(ExitCode::SUCCESS)
}

fn map(args: MapArgs) -> anyhow::Result<ExitCode> {
    if args.verify {
        println!("{}", shiprage::map::verify(&args.project)?);
    } else if args.check {
        shiprage::map::check(&args.project)?;
        println!("PROJECT.md matches the project");
    } else if let Some(change) = args.log {
        println!("CHANGELOG.md {}", shiprage::map::log(&args.project, &change)?);
    } else if let Some(out) = args.pdf {
        let pdf = shiprage::dossier::pdf(&args.project, &args.lang, args.style)?;
        std::fs::write(&out, &pdf)?;
        println!("{} ({} pages)", out.display(), shiprage::pack::print::page_count(&pdf));
    } else {
        let todo = shiprage::map::write(&args.project)?;
        println!("{}", args.project.join("PROJECT.md").display());
        if !todo.is_empty() {
            eprintln!("still to describe:\n  {}", todo.join("\n  "));
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn phone(url: &str, out: Option<std::path::PathBuf>) -> anyhow::Result<ExitCode> {
    let started = Instant::now();
    let done = shiprage::phone::run(&shiprage::shot::target(url)?)?;
    match out {
        Some(path) => std::fs::write(path, done.report)?,
        None => println!("{}", done.report),
    }
    eprintln!("shiprage phone: {} serious problem(s) in {:.1}s", done.serious, started.elapsed().as_secs_f32());
    Ok(if done.serious > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS })
}

async fn sign(args: SignArgs) -> anyhow::Result<ExitCode> {
    if args.verify {
        let marks = shiprage::sign::find(&args.target).await?;
        marks.iter().for_each(|m| println!("{m}"));
        eprintln!("shiprage sign: {} mark(s) in {}", marks.len(), args.target);
        return Ok(if marks.is_empty() { ExitCode::from(1) } else { ExitCode::SUCCESS });
    }
    let root = std::path::Path::new(&args.target);
    let name = match args.name {
        Some(name) => name,
        None => std::fs::canonicalize(root)?.file_name().map_or("site".into(), |n| n.to_string_lossy().into_owned()),
    };
    for file in shiprage::sign::write(root, &name, &args.kind)? {
        println!("{}", file.display());
    }
    Ok(ExitCode::SUCCESS)
}

fn night(args: NightArgs) -> anyhow::Result<ExitCode> {
    shiprage::night::check_mode(&args.permission_mode)?;
    let studio = shiprage::client::Studio(args.root);
    if args.dry_run {
        for (client, task) in shiprage::night::plan(&studio, &args.clients)? {
            println!("{}: {task:?}", client.name);
        }
        return Ok(ExitCode::SUCCESS);
    }
    let agent = args.agent.or_else(Agent::preferred).context("install Claude Code or Codex first")?;
    if agent == Agent::Codex && args.permission_mode != "auto" {
        anyhow::bail!("--permission-mode is for Claude Code. Codex always works inside the client's folder");
    }
    let opt = shiprage::night::Options {
        agent,
        jobs: args.jobs.into(),
        limit: Duration::from_secs(args.limit * 60),
        permission_mode: args.permission_mode,
        network: args.network,
        plugin: args.plugin,
        only: args.clients,
    };
    let report = shiprage::night::run(&studio, &opt, |line| eprintln!("{line}"))?;
    println!("{}", report.display());
    Ok(ExitCode::SUCCESS)
}

fn server(args: ServerArgs) -> anyhow::Result<ExitCode> {
    let servers = shiprage::server::Servers::new(shiprage::client::Studio(args.root))?;
    match args.action {
        ServerAction::Open { client, target, port, hours, identity } => {
            println!("{}", servers.open(&client, &target, port, hours, identity.as_deref())?);
        }
        ServerAction::Run { client, command } => return Ok(ExitCode::from(servers.run(&client, &command)?)),
        ServerAction::Close { client } => {
            let (text, gone) = servers.close(&client)?;
            println!("{text}");
            return Ok(if gone { ExitCode::SUCCESS } else { ExitCode::from(1) });
        }
        ServerAction::List => println!("{}", servers.list()?),
    }
    Ok(ExitCode::SUCCESS)
}

async fn update(check: bool, yes: bool) -> anyhow::Result<ExitCode> {
    let state = shiprage::update::check().await?;
    if !state.is_news() {
        println!("shiprage {} is the latest version", env!("CARGO_PKG_VERSION"));
        return Ok(ExitCode::SUCCESS);
    }
    println!(
        "shiprage {} ({}), you have {}\n\n{}\n",
        state.version,
        state.date,
        env!("CARGO_PKG_VERSION"),
        state.notes
    );
    if check {
        return Ok(ExitCode::SUCCESS);
    }
    if !yes {
        if !std::io::stdin().is_terminal() {
            println!("Install it with: shiprage update --yes");
            return Ok(ExitCode::SUCCESS);
        }
        print!("Install it now? [y/N] ");
        std::io::stdout().flush()?;
        let mut answer = String::new();
        std::io::stdin().read_line(&mut answer)?;
        if !["y", "yes", "s", "si", "sí"].contains(&answer.trim().to_lowercase().as_str()) {
            return Ok(ExitCode::SUCCESS);
        }
    }
    shiprage::update::install(&state)?;
    Ok(ExitCode::SUCCESS)
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.to_string() } else { format!("{}…", s.chars().take(n - 1).collect::<String>()) }
}
