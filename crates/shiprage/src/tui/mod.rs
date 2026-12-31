//! The studio in a terminal: every client on one screen, what each one needs, and the actions that
//! move it forward. Works in Windows Terminal, macOS and Linux, and over SSH.

mod frame;
mod name;
mod state;
mod view;

use std::io::stdout;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
};
use ratatui::crossterm::execute;
use ratatui::widgets::ListState;
use ratatui::{DefaultTerminal, Terminal};

use crate::agent::Agent;
use crate::client::{Stage, Studio};
use crate::interview::QUESTIONS;
use crate::update::State;
pub(crate) use state::spanish;
use state::{Card, STAGES, Who, stage_name};

/// How often the board looks at the folder again: an agent may be working on it.
const REFRESH: Duration = Duration::from_secs(2);

/// What the questions on screen are for.
#[derive(PartialEq)]
enum Purpose {
    New,
    Interview,
    Note,
    Approve,
}

struct Form {
    purpose: Purpose,
    /// Question and hint.
    questions: Vec<(String, String)>,
    answers: Vec<String>,
    at: usize,
}

struct App {
    studio: Studio,
    plugin: Option<PathBuf>,
    cards: Vec<Card>,
    list: ListState,
    form: Option<Form>,
    /// The action under the cursor, while the user is choosing one.
    menu: Option<usize>,
    page: Option<Page>,
    message: String,
    spanish: bool,
    person: Option<String>,
    hour: Option<u8>,
    colours: view::Colours,
    /// A newer version, when there is one.
    news: Option<State>,
    /// First line of the changelog on the screen.
    from: u16,
}

/// A screen that covers the board.
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Help,
    /// Bugs, ideas, donations and who makes this.
    Support,
    /// What changed in the version that is waiting.
    News,
}

/// What can be done on the support page: letter, name and why in both languages, address on the screen
/// and address that is opened.
struct Way {
    key: char,
    en: [&'static str; 2],
    es: [&'static str; 2],
    shown: &'static str,
    url: &'static str,
}

const WAYS: [Way; 4] = [
    Way {
        key: 'd',
        en: ["Support the project", "There is no paid version. Donations and sponsors keep it going."],
        es: ["Apoyar el proyecto", "No hay versión de pago. Se mantiene con donaciones y patrocinadores."],
        shown: "github.com/soyrageagency/shiprage#support-the-project",
        url: "https://github.com/soyrageagency/shiprage#support-the-project",
    },
    Way {
        key: 'b',
        en: ["Report a bug", "Say what you did and what happened. Leave client data out."],
        es: ["Avisar de un error", "Cuenta qué hiciste y qué pasó. Sin datos de clientes."],
        shown: "github.com/soyrageagency/shiprage/issues",
        url: "https://github.com/soyrageagency/shiprage/issues/new?template=bug.yml",
    },
    Way {
        key: 'i',
        en: ["Suggest an idea", "What would save you time with your clients?"],
        es: ["Proponer una idea", "¿Qué te ahorraría tiempo con tus clientes?"],
        shown: "github.com/soyrageagency/shiprage/issues",
        url: "https://github.com/soyrageagency/shiprage/issues/new?template=idea.yml",
    },
    Way {
        key: 'w',
        en: ["Work with NowRage", "The studio behind shiprage audits, redesigns or builds it for you."],
        es: ["Trabajar con NowRage", "El estudio que hace shiprage lo audita, rediseña o construye por ti."],
        shown: "nowrage.net, contact@soyrage.es",
        url: "https://nowrage.net/?utm_source=shiprage&utm_medium=tui&utm_campaign=oss",
    },
];

#[derive(Debug, PartialEq)]
enum After {
    Nothing,
    Quit,
    Agent,
    Update,
}

pub fn run(root: PathBuf, plugin: Option<PathBuf>) -> Result<()> {
    let mut app = App::new(root, plugin)?;
    // The network may be slow or absent: the board does not wait for it.
    let (tell, news) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tell.send(crate::update::daily());
    });
    let mut terminal = start();
    let done = app.main(&mut terminal, &news);
    stop();
    if let (Ok(true), Some(news)) = (&done, &app.news) {
        return crate::update::install(news);
    }
    if done.is_ok() {
        println!(
            "{}",
            app.t(
                "shiprage is free, by NowRage (nowrage.net). Support it, report a bug or share an idea:\n\
                 https://github.com/soyrageagency/shiprage",
                "shiprage es gratis, de NowRage (nowrage.net). Apóyalo, avisa de un error o propón una idea:\n\
                 https://github.com/soyrageagency/shiprage",
            )
        );
    }
    done.map(|_| ())
}

/// The board as it is now, as an SVG picture of a terminal of `size`, such as `100x30`. Keys to press
/// first go after a colon: `100x30:f` is the support page.
pub fn frame(root: PathBuf, size: &str) -> Result<String> {
    let (size, keys) = size.split_once(':').unwrap_or((size, ""));
    let sides = size.split_once('x').and_then(|(w, h)| Some((w.parse::<u16>().ok()?, h.parse::<u16>().ok()?)));
    let Some((w, h)) = sides.filter(|(w, h)| (20..=400).contains(w) && (6..=200).contains(h)) else {
        bail!("`{size}` is not a size. Use columns x rows, such as 100x30");
    };
    let mut app = App::new(root, None)?;
    app.colours = view::Colours::Exact;
    app.news = Some(State::load()).filter(State::is_news);
    for key in keys.chars() {
        app.key(KeyEvent::from(if key == '>' { KeyCode::Enter } else { KeyCode::Char(key) }))?;
    }
    let mut terminal = Terminal::new(TestBackend::new(w, h))?;
    terminal.draw(|f| app.draw(f))?;
    Ok(frame::svg(terminal.backend().buffer()))
}

fn start() -> DefaultTerminal {
    let terminal = ratatui::init();
    // Without it a pasted line break would count as Enter. Old consoles do not have it.
    let _ = execute!(stdout(), EnableBracketedPaste);
    terminal
}

fn stop() {
    let _ = execute!(stdout(), DisableBracketedPaste);
    ratatui::restore();
}

impl App {
    fn new(root: PathBuf, plugin: Option<PathBuf>) -> Result<Self> {
        let account = ["USERNAME", "USER"].iter().find_map(|k| std::env::var(k).ok());
        let mut app = App {
            studio: Studio(root),
            plugin,
            cards: Vec::new(),
            list: ListState::default(),
            form: None,
            menu: None,
            page: None,
            message: String::new(),
            spanish: state::spanish(),
            person: account.and_then(|a| state::person(&a)),
            hour: state::hour(),
            colours: view::Colours::detect(),
            news: None,
            from: 0,
        };
        app.load()?;
        Ok(app)
    }

    fn t(&self, en: &'static str, es: &'static str) -> &'static str {
        state::t(self.spanish, en, es)
    }

    fn load(&mut self) -> Result<()> {
        let slug = self.selected().map(|c| c.client.slug.clone());
        self.cards = state::cards(&self.studio)?;
        self.select(slug.as_deref());
        Ok(())
    }

    /// The first client is the one that matters most, so it is the default.
    fn select(&mut self, slug: Option<&str>) {
        let at = self.cards.iter().position(|c| Some(c.client.slug.as_str()) == slug).unwrap_or(0);
        self.list.select((!self.cards.is_empty()).then_some(at));
    }

    fn selected(&self) -> Option<&Card> {
        self.cards.get(self.list.selected()?)
    }

    /// Returns whether the person asked for the new version.
    fn main(&mut self, terminal: &mut DefaultTerminal, news: &mpsc::Receiver<Option<State>>) -> Result<bool> {
        let mut waiting = self.opening(terminal)?;
        loop {
            if let Ok(found) = news.try_recv() {
                self.news = found;
            }
            self.announce();
            terminal.draw(|f| self.draw(f))?;
            let event = match waiting.take() {
                Some(key) => Event::Key(key),
                None if event::poll(REFRESH)? => event::read()?,
                None => {
                    if self.form.is_none() && self.menu.is_none() {
                        // A record may be half written; the next look will find it whole.
                        let _ = self.load();
                    }
                    continue;
                }
            };
            let after = match event {
                Event::Key(key) if key.kind == KeyEventKind::Press => self.key(key),
                Event::Paste(text) => {
                    self.paste(&text);
                    Ok(After::Nothing)
                }
                _ => Ok(After::Nothing),
            };
            match after {
                Ok(After::Quit) => return Ok(false),
                Ok(After::Update) => return Ok(true),
                Ok(After::Agent) => {
                    self.message = self.agent(terminal).err().map(|e| format!("{e:#}")).unwrap_or_default();
                    self.load()?;
                }
                Ok(After::Nothing) => {}
                // A refused action is an answer, not a crash.
                Err(e) => self.message = format!("{e:#}"),
            }
        }
    }

    /// The changelog of a new version opens by itself once, and never over something being written.
    fn announce(&mut self) {
        let free = self.form.is_none() && self.menu.is_none() && self.page.is_none();
        if let Some(news) = self.news.as_mut().filter(|n| free && n.seen != n.version) {
            news.seen.clone_from(&news.version);
            let _ = news.save();
            (self.page, self.from) = (Some(Page::News), 0);
        }
    }

    /// The name rises into place. Any key ends it, and a letter also does what it does on the board.
    fn opening(&mut self, terminal: &mut DefaultTerminal) -> Result<Option<KeyEvent>> {
        let quiet = ["NO_COLOR", "CI"].iter().any(|k| std::env::var_os(k).is_some_and(|v| !v.is_empty()));
        let size = terminal.size()?;
        if quiet || size.width < 70 || size.height < 20 {
            return Ok(None);
        }
        let started = Instant::now();
        loop {
            let seconds = started.elapsed().as_secs_f32();
            if seconds >= name::OPENING {
                return Ok(None);
            }
            terminal.draw(|f| self.draw_opening(f, seconds))?;
            if !event::poll(Duration::from_millis(25))? {
                continue;
            }
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                return Ok(matches!(key.code, KeyCode::Char(c) if c != ' ').then_some(key));
            }
        }
    }

    fn paste(&mut self, text: &str) {
        if let Some(form) = &mut self.form {
            form.answers[form.at].push_str(&text.replace("\r\n", " ").replace(['\r', '\n'], " "));
        }
    }

    fn key(&mut self, key: KeyEvent) -> Result<After> {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Ok(After::Quit);
        }
        if self.form.is_some() {
            self.write(key.code)?;
            return Ok(After::Nothing);
        }
        self.message.clear();
        if let Some(page) = self.page {
            return match key.code {
                KeyCode::Char('l') => self.command('l'),
                KeyCode::Char('q') => Ok(After::Quit),
                KeyCode::Char('u') if page == Page::News => Ok(After::Update),
                KeyCode::Char('w') if page == Page::News => {
                    let url = self.news.as_ref().map(State::url).unwrap_or_default();
                    let opened = state::browse(&url).is_ok();
                    self.message = format!(
                        "{} {url}",
                        if opened { self.t("Opening", "Abriendo") } else { self.t("Open", "Abre") }
                    );
                    Ok(After::Nothing)
                }
                KeyCode::Down | KeyCode::Char('j') if page == Page::News => {
                    self.from += 1; // the drawing stops it at the last line
                    Ok(After::Nothing)
                }
                KeyCode::Up | KeyCode::Char('k') if page == Page::News => {
                    self.from = self.from.saturating_sub(1);
                    Ok(After::Nothing)
                }
                KeyCode::Char(c) if page == Page::Support && WAYS.iter().any(|w| w.key == c) => {
                    self.visit(c);
                    Ok(After::Nothing)
                }
                KeyCode::Char(c @ ('f' | 'n')) if page == Page::Help => {
                    self.page = None;
                    self.command(c)
                }
                _ => {
                    self.page = None;
                    Ok(After::Nothing)
                }
            };
        }
        if let (Some(at), Some(card)) = (self.menu, self.selected()) {
            let actions = state::actions(card, self.spanish);
            match key.code {
                KeyCode::Down | KeyCode::Char('j') => self.menu = Some((at + 1) % actions.len()),
                KeyCode::Up | KeyCode::Char('k') => self.menu = Some((at + actions.len() - 1) % actions.len()),
                KeyCode::Esc | KeyCode::Left => self.menu = None,
                KeyCode::Enter => {
                    self.menu = None;
                    return self.act(actions[at.min(actions.len() - 1)].key);
                }
                KeyCode::Char('l') => self.spanish = !self.spanish,
                KeyCode::Char(c) => {
                    self.menu = None;
                    return self.command(c);
                }
                _ => {}
            }
            return Ok(After::Nothing);
        }
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => self.step(1),
            KeyCode::Up | KeyCode::Char('k') => self.step(-1),
            KeyCode::Enter if self.cards.is_empty() => return self.command('n'),
            KeyCode::Enter | KeyCode::Right => self.menu = self.selected().map(|_| 0),
            KeyCode::Esc => self.message = self.t("Press q to leave.", "Pulsa q para salir.").into(),
            KeyCode::Char(c) => return self.command(c),
            _ => {}
        }
        Ok(After::Nothing)
    }

    fn step(&mut self, by: isize) {
        if let Some(at) = self.list.selected() {
            self.list.select(Some(at.saturating_add_signed(by).min(self.cards.len().saturating_sub(1))));
        }
    }

    /// The letters that work from anywhere on the board.
    fn command(&mut self, c: char) -> Result<After> {
        match c {
            'q' => return Ok(After::Quit),
            '?' | 'h' => self.page = Some(Page::Help),
            'f' => self.page = Some(Page::Support),
            'l' => self.spanish = !self.spanish,
            'u' if self.news.is_some() => (self.page, self.from) = (Some(Page::News), 0),
            'u' => {
                self.message =
                    self.t("This is the latest version we know of.", "Es la última versión que conocemos.").into();
            }
            'n' => {
                let questions = vec![
                    (
                        self.t("What is the client called?", "¿Cómo se llama el cliente?"),
                        self.t("The name of the business.", "El nombre del negocio."),
                    ),
                    (
                        self.t("Which language do they read?", "¿En qué idioma lee?"),
                        self.t("en, es, fr, de, it or pt. Blank: en.", "es, en, fr, de, it o pt. En blanco: es."),
                    ),
                ];
                self.ask(Purpose::New, questions);
            }
            c if self.selected().is_some() => return self.act(c),
            _ => {}
        }
        Ok(After::Nothing)
    }

    /// Opens one of the addresses of the support page. Over SSH there is no browser, so it is also written.
    fn visit(&mut self, key: char) {
        let Some(way) = WAYS.iter().find(|w| w.key == key) else { return };
        let opened = state::browse(way.url).is_ok();
        let said = if opened { self.t("Opening", "Abriendo") } else { self.t("Open", "Abre") };
        self.message = format!("{said} {}", way.shown);
    }

    /// The letters that do something with the selected client.
    fn act(&mut self, c: char) -> Result<After> {
        let Some(card) = self.selected() else { return Ok(After::Nothing) };
        let (slug, stage, approved) =
            (card.client.slug.clone(), card.client.stage, card.client.demo_approved.is_some());
        match c {
            'c' => return Ok(After::Agent),
            'i' => {
                let answers = card.answers.clone();
                let spanish = self.spanish;
                let all = QUESTIONS.iter().map(|q| if spanish { (q.es, q.hint_es) } else { (q.en, q.hint_en) });
                self.ask(Purpose::Interview, all.collect());
                if let (Some(form), Some(answers)) = (&mut self.form, answers) {
                    form.at = answers.iter().position(String::is_empty).unwrap_or(0);
                    form.answers = answers;
                }
            }
            'm' => self.ask(
                Purpose::Note,
                vec![(
                    self.t("What should the AI remember next time?", "¿Qué debe recordar la IA la próxima vez?"),
                    self.t(
                        "A taste, a promise, a correction. Never passwords.",
                        "Un gusto, una promesa, una corrección. Nunca contraseñas.",
                    ),
                )],
            ),
            'a' if stage != Stage::Demo => {
                self.message = self
                    .t("There is no demo waiting for an answer.", "No hay ninguna demo pendiente de respuesta.")
                    .into();
            }
            'a' => self.ask(
                Purpose::Approve,
                vec![
                    (
                        self.t("Who approved the demo?", "¿Quién ha aprobado la demo?"),
                        self.t("Name and role: Marta, the owner.", "Nombre y cargo: Marta, la dueña."),
                    ),
                    (
                        self.t("Where did they say so?", "¿Dónde lo ha dicho?"),
                        self.t("WhatsApp, an email, a call...", "WhatsApp, un correo, una llamada..."),
                    ),
                ],
            ),
            'e' if stage == Stage::Demo && !approved => {
                self.studio.note(&slug, state::SENT)?;
                self.load()?;
                self.message =
                    self.t("Noted. When they say yes, press a.", "Apuntado. Cuando diga que sí, pulsa a.").into();
            }
            'o' => {
                let path = card.demo.clone().unwrap_or_else(|| self.studio.0.join(&slug));
                state::open(&path)?;
                self.message = format!("{} {}", self.t("Opened", "Abierto:"), path.display());
            }
            's' => {
                if stage == Stage::Demo && !approved && self.spanish {
                    // The record refuses this too, in English.
                    bail!("La web real empieza cuando el cliente aprueba la demo. Si ya ha dicho que sí, pulsa a.");
                }
                let next = STAGES.into_iter().find(|s| *s > stage).unwrap_or(Stage::Live);
                self.studio.stage(&slug, next)?;
                self.load()?;
                self.message = match next {
                    Stage::Live => self
                        .t(
                            "Published, well done. If shiprage helped you, press f to support it.",
                            "Publicada, enhorabuena. Si shiprage te ha ayudado, pulsa f para apoyarlo.",
                        )
                        .into(),
                    _ => format!("{} {}.", self.t("Now at:", "Ahora en:"), stage_name(next, self.spanish)),
                };
            }
            _ => {}
        }
        Ok(After::Nothing)
    }

    fn ask(&mut self, purpose: Purpose, questions: Vec<(&str, &str)>) {
        let questions: Vec<_> = questions.into_iter().map(|(q, h)| (q.to_string(), h.to_string())).collect();
        self.form = Some(Form { purpose, answers: vec![String::new(); questions.len()], questions, at: 0 });
    }

    fn write(&mut self, code: KeyCode) -> Result<()> {
        let Some(form) = &mut self.form else { return Ok(()) };
        match code {
            // Leaving an interview halfway keeps what was answered.
            KeyCode::Esc if form.purpose == Purpose::Interview && form.answers.iter().any(|a| !a.trim().is_empty()) => {
                self.finish()?
            }
            KeyCode::Esc => self.form = None,
            KeyCode::Up if form.at > 0 => form.at -= 1,
            KeyCode::Enter | KeyCode::Down if form.at + 1 < form.questions.len() => form.at += 1,
            KeyCode::Enter => self.finish()?,
            KeyCode::Backspace => {
                form.answers[form.at].pop();
            }
            KeyCode::Char(c) => form.answers[form.at].push(c),
            _ => {}
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<()> {
        let Some(form) = self.form.take() else { return Ok(()) };
        let answer = |i: usize| form.answers.get(i).map(|a| a.trim()).unwrap_or_default();
        let slug = self.selected().map(|c| c.client.slug.clone()).unwrap_or_default();
        match form.purpose {
            Purpose::New if answer(0).is_empty() => return Ok(()),
            Purpose::New => {
                let language = if answer(1).is_empty() { self.t("en", "es") } else { answer(1) };
                let client = self.studio.create(answer(0), language)?;
                self.load()?;
                self.select(Some(&client.slug));
                self.message =
                    self.t("Client opened. Press enter to start.", "Cliente abierto. Pulsa enter para empezar.").into();
            }
            Purpose::Interview => {
                let Some(card) = self.selected() else { return Ok(()) };
                let folder = self.studio.0.join(&slug).join("docs");
                let file = folder.join("interview.md");
                // An interview somebody else has worked on may already hold decisions: keep it.
                let ours = card.answers.is_some() || !file.exists();
                let file = if ours { file } else { folder.join("interview-terminal.md") };
                std::fs::write(&file, crate::interview::document(&card.client.name, &form.answers, self.spanish))?;
                self.load()?;
                self.message = format!("{} {}", self.t("Saved in", "Guardado en"), file.display());
            }
            Purpose::Note if answer(0).is_empty() => {}
            Purpose::Note => {
                self.studio.note(&slug, answer(0))?;
                self.load()?;
                self.message = self.t("Noted.", "Apuntado.").into();
            }
            Purpose::Approve if answer(0).is_empty() || answer(1).is_empty() => {
                self.message = self
                    .t("Not saved: both answers are needed.", "No se ha guardado: hacen falta las dos respuestas.")
                    .into();
            }
            Purpose::Approve => {
                self.studio.approve(&slug, answer(0), answer(1))?;
                self.load()?;
                self.message =
                    self.t("Noted. The real site is unlocked.", "Apuntado. Ya se puede hacer la web real.").into();
            }
        }
        Ok(())
    }

    /// Hands the terminal to Claude Code or Codex and takes it back afterwards.
    fn agent(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        let Some(card) = self.selected() else { return Ok(()) };
        let Some(agent) = Agent::preferred() else {
            bail!(self.t(
                "Install Claude Code (https://code.claude.com) or Codex (https://developers.openai.com/codex), then: shiprage setup",
                "Instala Claude Code (https://code.claude.com) o Codex (https://developers.openai.com/codex) y luego: shiprage setup",
            ))
        };
        let mut command = agent.command();
        if let Some(plugin) = self.plugin.as_ref().filter(|_| agent == Agent::Claude) {
            command.arg("--plugin-dir").arg(plugin);
        }
        command.arg(agent.resume(&card.client.slug));
        stop();
        let done = command.status();
        *terminal = start();
        terminal.clear()?;
        done.map(|_| ()).with_context(|| format!("cannot open {}", agent.name()))
    }

    fn waiting_for_you(&self) -> bool {
        self.cards.first().is_some_and(|c| c.who == Who::You)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str) -> App {
        let mut app = App::new(state::tests::studio(name).0, None).unwrap();
        app.spanish = true;
        app.person = Some("Marta".into());
        app.hour = Some(10);
        app
    }

    fn screen(app: &mut App, w: u16, h: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
        terminal.draw(|f| app.draw(f)).unwrap();
        terminal.backend().to_string()
    }

    fn press(app: &mut App, code: KeyCode) -> Result<After> {
        app.key(KeyEvent::from(code))
    }

    fn write(app: &mut App, text: &str) {
        text.chars().for_each(|c| assert_eq!(press(app, KeyCode::Char(c)).unwrap(), After::Nothing));
    }

    #[test]
    fn a_client_goes_from_name_to_interview_without_leaving_the_keyboard() {
        let mut app = app("keyboard");
        let root = app.studio.0.clone();
        let first = screen(&mut app, 100, 30);
        assert!(first.contains("Hola, Marta. Buenos días.") && first.contains("abrir tu primer cliente"), "{first}");

        write(&mut app, "n");
        // Letters that are commands on the board are only letters here.
        write(&mut app, "Quiosco Añil");
        press(&mut app, KeyCode::Enter).unwrap();
        write(&mut app, "es");
        press(&mut app, KeyCode::Enter).unwrap();
        assert!(screen(&mut app, 100, 30).contains("Quiosco Añil"));

        write(&mut app, "i");
        write(&mut app, "Prensa y café");
        for _ in 0..QUESTIONS.len() {
            press(&mut app, KeyCode::Enter).unwrap();
        }
        let file = root.join("quiosco-anil/docs/interview.md");
        let saved = std::fs::read_to_string(&file).unwrap();
        assert!(saved.contains("Prensa y café") && saved.contains("## Ask the client"));
        assert!(screen(&mut app, 100, 30).contains("Faltan 9 respuestas"));

        // Coming back continues at the first blank, and leaving halfway loses nothing.
        write(&mut app, "i");
        write(&mut app, "Café");
        press(&mut app, KeyCode::Esc).unwrap();
        let saved = std::fs::read_to_string(&file).unwrap();
        assert!(saved.contains("Prensa y café") && saved.contains("\nCafé\n"));
        assert!(screen(&mut app, 100, 30).contains("Faltan 8 respuestas"));

        // Refused actions explain themselves.
        write(&mut app, "ss");
        assert!(press(&mut app, KeyCode::Char('s')).unwrap_err().to_string().contains("aprueba la demo"));
        app.spanish = false;
        assert!(press(&mut app, KeyCode::Char('s')).unwrap_err().to_string().contains("approved demo"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn enter_opens_the_menu_and_the_first_action_is_the_right_one() {
        let mut app = app("menu");
        let root = app.studio.0.clone();
        app.studio.create("Peluquería Lola", "es").unwrap();
        app.studio.stage("peluqueria-lola", Stage::Demo).unwrap();
        app.load().unwrap();
        assert!(screen(&mut app, 100, 30).contains("Peluquería Lola espera tu visto bueno a la demo."));

        press(&mut app, KeyCode::Enter).unwrap();
        for size in [(100, 30), (80, 24), (40, 12)] {
            assert!(screen(&mut app, size.0, size.1).contains("Ver la demo con la IA"), "{size:?}");
        }
        press(&mut app, KeyCode::Down).unwrap();
        press(&mut app, KeyCode::Enter).unwrap();
        assert!(app.menu.is_none());
        assert_eq!(app.cards[0].step, state::Step::Answer(0));

        // The letters work with the menu open or closed, and Esc never leaves the program.
        press(&mut app, KeyCode::Enter).unwrap();
        press(&mut app, KeyCode::Char('a')).unwrap();
        assert!(app.form.is_some());
        press(&mut app, KeyCode::Esc).unwrap();
        assert_eq!(press(&mut app, KeyCode::Esc).unwrap(), After::Nothing);
        assert_eq!(press(&mut app, KeyCode::Char('c')).unwrap(), After::Agent);
        assert_eq!(press(&mut app, KeyCode::Char('q')).unwrap(), After::Quit);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_board_says_what_to_do_why_and_who_makes_it() {
        let mut app = app("clear");
        let root = app.studio.0.clone();
        for (name, stage) in [("Lola", Stage::Demo), ("Norte", Stage::Interview), ("Umbría", Stage::Live)] {
            let slug = app.studio.create(name, "es").unwrap().slug;
            let _ = app.studio.stage(&slug, stage);
        }
        app.load().unwrap();
        let board = screen(&mut app, 120, 40);
        for text in ["Te toca a ti", "Fase 3 de 6", "Ahora", "Después", "Qué puedes hacer", "NowRage", "apoyar"] {
            assert!(board.contains(text), "{text}: {board}");
        }
        // The credit and the way to help are on the smallest complete screen too.
        assert!(screen(&mut app, 80, 24).contains("NowRage"));

        write(&mut app, "f");
        for (w, h) in [(120, 40), (80, 24)] {
            let support = screen(&mut app, w, h);
            for text in ["Apoyar el proyecto", "Avisar de un error", "Proponer una idea", "contact@soyrage.es"] {
                assert!(support.contains(text), "{text}: {support}");
            }
        }
        press(&mut app, KeyCode::Esc).unwrap();
        assert!(app.page.is_none());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_new_version_shows_its_changes_and_waits_for_a_yes() {
        let mut app = app("news");
        let notes =
            "### Added\n- A manual for **developers**\n\n### Fixed\n".to_string() + &"- One more thing\n".repeat(60);
        let news = State { version: "9.0.0".into(), date: "2027-02-01".into(), notes, ..State::default() };
        app.news = Some(State { seen: "9.0.0".into(), ..news });
        app.announce();
        assert!(app.page.is_none(), "it opens by itself only once");
        assert!(screen(&mut app, 120, 40).contains("9.0.0"), "but it stays in sight");
        press(&mut app, KeyCode::Char('u')).unwrap();
        let page = screen(&mut app, 100, 30);
        for text in ["shiprage 9.0.0", "1 de febrero de 2027", "Added", "A manual for developers", "instalar"] {
            assert!(page.contains(text), "{text}: {page}");
        }
        for _ in 0..500 {
            press(&mut app, KeyCode::Down).unwrap();
        }
        assert!(screen(&mut app, 100, 30).contains("One more thing"));
        press(&mut app, KeyCode::Up).unwrap();
        assert_eq!(press(&mut app, KeyCode::Char('u')).unwrap(), After::Update);
        press(&mut app, KeyCode::Esc).unwrap();
        assert!(app.page.is_none());
    }

    #[test]
    fn every_screen_fits_every_terminal() {
        let mut app = app("sizes");
        let root = app.studio.0.clone();
        for clients in [0, 1, 9] {
            for i in app.cards.len()..clients {
                app.studio.create(&format!("Restaurante La Barraca de la Albufera número {i}"), "es").unwrap();
            }
            app.load().unwrap();
            for (w, h) in [(1, 1), (10, 3), (20, 6), (40, 12), (59, 17), (80, 24), (100, 30), (160, 45), (300, 90)] {
                for es in [true, false] {
                    app.spanish = es;
                    app.menu = None;
                    screen(&mut app, w, h);
                    app.menu = (clients > 0).then_some(0);
                    screen(&mut app, w, h);
                    for page in [Page::Help, Page::Support, Page::News] {
                        app.page = Some(page);
                        screen(&mut app, w, h);
                    }
                    app.page = None;
                    app.command('n').unwrap();
                    screen(&mut app, w, h);
                    app.form = None;
                }
            }
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_picture_is_whole_and_refuses_a_wrong_size() {
        let root = state::tests::studio("frame");
        root.create("Tinta & Papel", "es").unwrap();
        let svg = frame(root.0.clone(), "100x30").unwrap();
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
        assert!(svg.contains("Tinta") && svg.contains("&amp;") && svg.contains("#1a86e0"));
        assert!(frame(root.0.clone(), "big").is_err() && frame(root.0.clone(), "0x0").is_err());
        std::fs::remove_dir_all(&root.0).unwrap();
    }
}
