//! How the studio is drawn. Blue is the only accent; yellow only ever means "this waits for you".

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Padding, Paragraph};

use super::state::{self, STAGES, Who, actions, ago, stage_name, t};
use super::{App, Page, WAYS, name};
use crate::client::Stage;

const BLUE: Color = Color::Rgb(26, 134, 224);
const YELLOW: Color = Color::Rgb(244, 215, 56);

#[derive(Clone, Copy, PartialEq)]
pub enum Colours {
    Exact,
    /// Terminals such as the one in macOS misread exact colours; they get the nearest of the 256.
    Few,
    None,
}

impl Colours {
    pub fn detect() -> Self {
        let is = |k: &str, values: &[&str]| std::env::var(k).is_ok_and(|v| values.contains(&v.as_str()));
        if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
            Colours::None
        } else if cfg!(windows) || is("COLORTERM", &["truecolor", "24bit"]) {
            Colours::Exact
        } else {
            Colours::Few
        }
    }

    fn apply(self, buf: &mut Buffer) {
        if self == Colours::Exact {
            return;
        }
        for cell in &mut buf.content {
            if self == Colours::None && cell.bg != Color::Reset {
                cell.modifier.insert(Modifier::REVERSED);
            }
            for colour in [&mut cell.fg, &mut cell.bg] {
                *colour = match *colour {
                    Color::Reset => Color::Reset,
                    _ if self == Colours::None => Color::Reset,
                    BLUE => Color::Indexed(32),
                    YELLOW => Color::Indexed(221),
                    other => other,
                };
            }
        }
    }
}

/// Breaks a text into lines of at most `width` columns.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let last = lines.last_mut().expect("starts with one");
        if last.is_empty() {
            last.push_str(word);
        } else if wide(last) + 1 + wide(word) <= width {
            last.push(' ');
            last.push_str(word);
        } else {
            lines.push(word.into());
        }
    }
    lines
}

fn wide(text: &str) -> usize {
    Span::raw(text).width()
}

fn fit(text: &str, width: usize) -> String {
    if wide(text) <= width {
        return text.into();
    }
    let mut short = text.to_string();
    while !short.is_empty() && wide(&short) >= width {
        short.pop();
    }
    short.trim_end().to_string() + "…"
}

/// Two texts on the same row, one at each side.
fn sides(mut left: Vec<Span<'static>>, right: Span<'static>, width: usize) -> Line<'static> {
    let used: usize = left.iter().map(Span::width).sum::<usize>() + right.width();
    left.push(Span::raw(" ".repeat(width.saturating_sub(used))));
    left.push(right);
    Line::from(left)
}

/// Blue up to where the client is, and what is left in shade.
fn track(stage: Stage, widths: [usize; 6]) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    for (s, width) in STAGES.into_iter().zip(widths) {
        spans.push(if s <= stage { "█".repeat(width).fg(BLUE) } else { "░".repeat(width).dim() });
        spans.push(Span::raw(" "));
    }
    spans.pop();
    spans
}

fn who(who: Who, es: bool) -> Span<'static> {
    match who {
        Who::You => Span::styled(t(es, " Your turn ", " Te toca a ti "), Style::new().fg(Color::Black).bg(YELLOW)),
        Who::Tonight => t(es, "The AI can do it", "Lo puede hacer la IA").bold(),
        Who::Client => t(es, "Waiting for the client", "Esperando al cliente").bold(),
        Who::Nobody => t(es, "Published", "Publicadas").bold(),
    }
}

fn keys(pairs: &[(&'static str, &'static str)], width: usize) -> Line<'static> {
    let mut spans: Vec<Span> = Vec::new();
    let mut used = 0;
    for (key, label) in pairs {
        used += wide(key) + wide(label) + 4;
        // Whole keys or nothing: half a word helps nobody.
        if used > width + 3 {
            break;
        }
        spans.extend([key.bold(), Span::raw(" "), label.dim(), Span::raw("   ")]);
    }
    Line::from(spans)
}

impl App {
    pub(super) fn draw(&mut self, f: &mut Frame) {
        let (page, small) = page(f.area());
        let es = self.spanish;
        let width = usize::from(page.width);
        let foot = if small { 1 } else { 3 };

        let mut greeting = Vec::new();
        let plain = self.form.is_none() && self.page.is_none();
        if plain {
            let hello = state::greeting(self.person.as_deref(), self.hour, self.cards.is_empty(), es);
            if !small || self.cards.is_empty() {
                greeting.push(Line::from(hello).bold());
            }
            if !self.cards.is_empty() && !(small && self.menu.is_some()) {
                if let Some(news) = state::night_news(&self.cards, es).filter(|_| !small) {
                    greeting.extend(wrap(&news, width).into_iter().map(Line::from));
                }
                greeting.extend(self.now(width));
            }
            greeting.push(Line::default());
        }

        let rows = usize::from(page.height).saturating_sub(greeting.len() + foot + usize::from(!small));
        let need = match self.page {
            Some(Page::Help) => 30,
            Some(Page::Support | Page::News) => 20,
            None => (self.cards.len() * 3 + 6).clamp(14, 24) as u16,
        };
        let title = if small { 0 } else { name::rows(page.width, rows as u16, need) };
        let [head, hello, body, _, foot] = Layout::vertical([
            Constraint::Length(if title > 0 { title + 1 } else { 0 }),
            Constraint::Length(greeting.len() as u16),
            Constraint::Fill(1),
            Constraint::Length(u16::from(!small)),
            Constraint::Length(foot as u16),
        ])
        .areas(page);
        if title > 0 {
            name::draw(f.buffer_mut(), head, title, None);
        }
        f.render_widget(Paragraph::new(greeting), hello);
        if self.form.is_some() {
            self.draw_form(f, body);
        } else if let Some(page) = self.page {
            match page {
                Page::Help => self.draw_help(f, body),
                Page::Support => self.draw_support(f, body),
                Page::News => self.draw_news(f, body),
            }
        } else if self.cards.is_empty() {
            self.draw_welcome(f, body);
        } else {
            self.draw_board(f, body);
        }
        self.draw_foot(f, foot);
        self.colours.apply(f.buffer_mut());
    }

    pub(super) fn draw_opening(&self, f: &mut Frame, seconds: f32) {
        let (page, _) = page(f.area());
        name::draw(f.buffer_mut(), page, name::TALL, Some(seconds));
        self.colours.apply(f.buffer_mut());
    }

    /// The one suggestion, with a mark when it is the user who is holding things up.
    fn now(&self, width: usize) -> Vec<Line<'static>> {
        let label = if self.waiting_for_you() {
            Span::styled(self.t(" Now ", " Ahora "), Style::new().fg(Color::Black).bg(YELLOW))
        } else {
            self.t("Now", "Ahora").fg(BLUE)
        };
        let indent = label.width() + 1;
        let mut text = state::suggestion(&self.cards, self.spanish);
        if let Some(first) = text.chars().next() {
            text.replace_range(..first.len_utf8(), &first.to_uppercase().to_string());
        }
        let lines = wrap(&text, width.saturating_sub(indent));
        let mut label = Some(label);
        lines
            .into_iter()
            .map(|l| {
                let start = label.take().unwrap_or_else(|| Span::raw(" ".repeat(indent - 1)));
                Line::from(vec![start, Span::raw(" "), l.bold()])
            })
            .collect()
    }

    fn draw_board(&mut self, f: &mut Frame, area: Rect) {
        // One column on narrow screens: the list, or the client that was opened.
        if area.width < 72 {
            return if self.menu.is_some() { self.draw_client(f, area) } else { self.draw_list(f, area) };
        }
        let list = (area.width * 9 / 25).clamp(34, 52);
        let [left, _, right] =
            Layout::horizontal([Constraint::Length(list), Constraint::Length(2), Constraint::Fill(1)]).areas(area);
        self.draw_list(f, left);
        let block = Block::new().borders(Borders::LEFT).border_style(Style::new().dim()).padding(Padding::left(2));
        let inside = block.inner(right);
        f.render_widget(block, right);
        self.draw_client(f, inside);
    }

    fn draw_list(&mut self, f: &mut Frame, area: Rect) {
        let es = self.spanish;
        let width = usize::from(area.width);
        let at = self.list.selected();
        let mut rows = Vec::new();
        let items: Vec<ListItem> = self
            .cards
            .iter()
            .enumerate()
            .map(|(i, card)| {
                let selected = at == Some(i);
                let mark = || if selected { "▌ ".fg(BLUE) } else { Span::raw("  ") };
                let stage = STAGES.iter().position(|s| *s == card.client.stage).unwrap_or(0) + 1;
                let stage = format!("{stage}/6 {}", stage_name(card.client.stage, es));
                let name = fit(&card.client.name, width.saturating_sub(wide(&stage) + 3));
                let brief = fit(&state::brief(card.step, es), width.saturating_sub(2));
                let room = width.saturating_sub(wide(&brief) + 2);
                let days = card.days.map(|d| (ago(d, es), format!("{d} d")));
                let days = match days {
                    Some((long, _)) if wide(&long) + 2 <= room => long,
                    Some((_, short)) if wide(&short) < room => short,
                    _ => String::new(),
                };
                let mut lines = Vec::new();
                // Clients are kept together by who has to move next.
                if i == 0 || self.cards[i - 1].who != card.who {
                    let many = self.cards.iter().filter(|c| c.who == card.who).count();
                    lines.push(Line::from(vec![who(card.who, es), format!(" {many}").dim()]));
                }
                lines.push(sides(vec![mark(), if selected { name.bold() } else { name.into() }], stage.into(), width));
                lines.push(sides(vec![mark(), brief.dim()], days.dim(), width));
                if i + 1 < self.cards.len() {
                    lines.push(Line::default());
                }
                rows.push(lines.len());
                ListItem::new(lines)
            })
            .collect();
        // Nothing is cut in silence: when the list does not fit, its last row says how many are left.
        let whole = usize::from(area.height) >= rows.iter().sum::<usize>();
        let [shown, more] = Layout::vertical([Constraint::Fill(1), Constraint::Length(u16::from(!whole))]).areas(area);
        let total = items.len();
        f.render_stateful_widget(List::new(items), shown, &mut self.list);
        if !whole {
            let mut room = usize::from(shown.height) + 1;
            let first = self.list.offset();
            let seen = rows[first..].iter().take_while(|r| (room >= **r).then(|| room -= **r).is_some()).count();
            let text = match (total.saturating_sub(first + seen), es) {
                (0, true) => format!("  {total} clientes, ↑ para ver los demás"),
                (0, false) => format!("  {total} clients, ↑ for the others"),
                (n, true) => format!("  ↓ {n} más"),
                (n, false) => format!("  ↓ {n} more"),
            };
            f.render_widget(Paragraph::new(text.dim()), more);
        }
    }

    fn draw_client(&self, f: &mut Frame, area: Rect) {
        let Some(card) = self.selected() else { return };
        let es = self.spanish;
        let (width, height) = (usize::from(area.width), usize::from(area.height));
        let c = &card.client;
        let actions = actions(card, es);

        let mut lines = vec![Line::from(fit(&c.name, width)).bold()];
        let interview = match (card.open, es) {
            (None, true) => "entrevista sin empezar".into(),
            (None, false) => "interview not started".into(),
            (Some(0), true) => "entrevista cerrada".into(),
            (Some(0), false) => "interview closed".into(),
            (Some(n), true) => format!("entrevista con {n} por contestar"),
            (Some(n), false) => format!("interview with {n} to answer"),
        };
        let since = state::note(&format!("{}: ", c.created), es).0;
        let about = match es {
            true => format!("Abierto el {since}, idioma {}, {interview}", c.language),
            false => format!("Opened {since}, language {}, {interview}", c.language),
        };
        // Name, what to do and the actions are always there. The rest comes in when there is room for it.
        let todo = wrap(&state::todo(card, es), width.saturating_sub(9));
        let next = wrap(state::after(card.step, es), width.saturating_sub(9));
        let mut spare = height.saturating_sub(1 + todo.len() + actions.len() + if self.menu.is_some() { 3 } else { 0 });
        let mut room = |rows: usize| (spare >= rows).then(|| spare -= rows).is_some();
        let gap = room(1);
        let known = room(1);
        let titles = room(2);
        let then = room(next.len());
        let names = STAGES.map(|s| stage_name(s, es));
        let widths = names.map(wide);
        let stages = widths.iter().sum::<usize>() + 5 <= width && room(5);

        if known {
            lines.push(Line::from(fit(&about, width)).dim());
        }
        if stages {
            lines.push(Line::default());
            let at = STAGES.iter().position(|s| *s == c.stage).unwrap_or(0) + 1;
            let place = if es { format!("Fase {at} de 6. ") } else { format!("Stage {at} of 6. ") };
            let meaning = fit(state::stage_meaning(c.stage, es), width.saturating_sub(wide(&place)));
            lines.push(Line::from(vec![place.into(), meaning.dim()]));
            lines.push(Line::from(track(c.stage, widths)));
            let mut labels = Vec::new();
            for (s, name) in STAGES.into_iter().zip(names) {
                labels.push(match s.cmp(&c.stage) {
                    std::cmp::Ordering::Less => name.into(),
                    std::cmp::Ordering::Equal => name.bold().fg(BLUE),
                    std::cmp::Ordering::Greater => name.dim(),
                });
                labels.push(Span::raw(" "));
            }
            lines.push(Line::from(labels));
        }
        if stages || gap {
            lines.push(Line::default());
        }
        if then {
            // The two halves of the same thought, one under the other.
            let label = |i: usize, text: &'static str| if i == 0 { format!("{text:<9}") } else { " ".repeat(9) };
            for (i, l) in todo.into_iter().enumerate() {
                lines.push(Line::from(vec![label(i, t(es, "Now", "Ahora")).fg(BLUE).bold(), l.bold()]));
            }
            for (i, l) in next.into_iter().enumerate() {
                lines.push(Line::from(vec![label(i, t(es, "Then", "Después")).dim(), l.into()]));
            }
        } else {
            lines.extend(todo.into_iter().map(Line::from));
        }
        if titles {
            lines.push(Line::default());
            lines.push(Line::from(vec![
                t(es, "What you can do", "Qué puedes hacer").bold(),
                t(es, "  press the letter", "  pulsa la letra").dim(),
            ]));
        }
        let column = actions.iter().map(|a| wide(&a.label)).max().unwrap_or(0) + 3;
        for (i, action) in actions.iter().enumerate() {
            let chosen = self.menu == Some(i);
            let label = fit(&action.label, width.saturating_sub(4));
            let short = if 4 + column + wide(action.short) <= width {
                format!("{}{}", " ".repeat(column - wide(&label)), action.short)
            } else {
                String::new()
            };
            lines.push(Line::from(vec![
                if chosen { "▌ ".fg(BLUE) } else { Span::raw("  ") },
                action.key.to_string().bold().fg(BLUE),
                Span::raw(" "),
                if chosen || (i == 0 && self.menu.is_none()) { label.bold() } else { label.into() },
                short.dim(),
            ]));
        }
        if let Some(action) = self.menu.and_then(|i| actions.get(i)) {
            if height > lines.len() + 2 {
                lines.push(Line::default());
            }
            lines.extend(wrap(action.hint, width).into_iter().map(|l| Line::from(l).dim()));
        }

        let mut facts = Vec::new();
        facts.push(format!("{} {}", t(es, "Folder", "Carpeta"), self.studio.0.join(&c.slug).display()));
        if let Some(a) = &c.demo_approved {
            facts.push(format!("{} {} ({})", t(es, "Demo approved by", "Demo aprobada por"), a.by, a.how));
        }
        if let Some((done, words)) = &card.night {
            facts.push(match (done, es) {
                (true, true) => "Anoche la IA terminó su parte. El resumen está en morning.md".into(),
                (true, false) => "The AI finished its part last night. The summary is in morning.md".into(),
                (false, true) => "Anoche el trabajo se quedó a medias. El motivo está en morning.md".into(),
                (false, false) => format!("Last night's work {words}. More in morning.md"),
            });
        }
        let room = height.saturating_sub(lines.len());
        if room > facts.len() * 2 + 1 {
            lines.extend([Line::default(), Line::from(t(es, "About this client", "Sobre este cliente")).bold()]);
            for fact in facts {
                lines.extend(wrap(&fact, width).into_iter().map(Line::from));
            }
        }
        // The newest notes, as many as fit.
        let room = height.saturating_sub(lines.len() + 2).min(6);
        let mut notes: Vec<Line> = Vec::new();
        for note in card.notes.iter().rev() {
            let (when, text) = state::note(note, es);
            let when = format!("{when:<8}");
            let folded = wrap(&text, width.saturating_sub(8));
            if notes.len() + folded.len() > room {
                break;
            }
            let rows = folded.into_iter().enumerate().map(|(i, l)| {
                Line::from(vec![if i == 0 { when.clone().dim() } else { Span::raw(" ".repeat(8)) }, l.into()])
            });
            let rows: Vec<Line> = rows.collect();
            notes.splice(0..0, rows);
        }
        if !notes.is_empty() {
            lines.extend([Line::default(), Line::from(t(es, "Latest notes", "Últimas notas")).bold()]);
            lines.append(&mut notes);
        }
        f.render_widget(Paragraph::new(lines), area);
    }

    fn draw_welcome(&self, f: &mut Frame, area: Rect) {
        let es = self.spanish;
        let width = usize::from(area.width).min(76);
        let mut lines = Vec::new();
        let steps = [
            t(
                es,
                "You open a client and answer ten questions about their business.",
                "Abres un cliente y respondes diez preguntas sobre su negocio.",
            ),
            t(es, "The AI makes a demo. You show it to the client.", "La IA hace una demo. Se la enseñas al cliente."),
            t(
                es,
                "When they say yes, the real site is built. You decide when to publish it.",
                "Cuando dice que sí, se hace la web real. Tú decides cuándo publicarla.",
            ),
        ];
        for (i, step) in steps.into_iter().enumerate() {
            for (j, l) in wrap(step, width.saturating_sub(3)).into_iter().enumerate() {
                let number = if j == 0 { format!("{}  ", i + 1) } else { "   ".into() };
                lines.push(Line::from(vec![number.bold().fg(BLUE), l.into()]));
            }
        }
        lines.push(Line::default());
        lines.push(Line::from(vec![
            " n ".bold().fg(Color::Black).bg(YELLOW),
            t(es, " open your first client", " abrir tu primer cliente").bold(),
        ]));
        lines.push(Line::default());
        lines.extend(talk(width, es));
        f.render_widget(Paragraph::new(lines), area);
    }

    fn draw_help(&self, f: &mut Frame, area: Rect) {
        let es = self.spanish;
        let width = usize::from(area.width).min(76);
        let title = |text: &'static str| Line::from(text).bold();
        let all: [(&str, &str); 11] = [
            ("n", t(es, "new client", "cliente nuevo")),
            ("c", t(es, "open the AI", "abrir la IA")),
            ("i", t(es, "interview", "entrevista")),
            ("m", t(es, "write a note", "apuntar una nota")),
            ("e", t(es, "demo sent", "demo enviada")),
            ("a", t(es, "demo approved", "demo aprobada")),
            ("o", t(es, "open demo or folder", "abrir demo o carpeta")),
            ("s", t(es, "next stage", "fase siguiente")),
            ("f", t(es, "support, bugs, ideas", "apoyo, errores, ideas")),
            ("l", t(es, "español", "english")),
            ("q", t(es, "quit", "salir")),
        ];
        let columns = (width / 24).clamp(1, 3);
        let mut list = Vec::new();
        for pair in all.chunks(columns) {
            let mut spans = Vec::new();
            for (key, label) in pair {
                spans.extend([key.bold().fg(BLUE), Span::raw(format!(" {label:<22}"))]);
            }
            list.push(Line::from(spans));
        }
        // A small screen has room for the keys and nothing else.
        if area.height < 26 {
            return f.render_widget(Paragraph::new(list), area);
        }
        let mut lines = vec![title(t(es, "Two ways to work", "Dos formas de trabajar"))];
        lines.extend(
            wrap(
                t(
                    es,
                    "Here: choose a client with the arrows and press enter to see what you can do.",
                    "Aquí: elige un cliente con las flechas y pulsa enter para ver qué puedes hacer.",
                ),
                width,
            )
            .into_iter()
            .map(Line::from),
        );
        lines.extend(talk(width, es));
        lines.extend([Line::default(), title(t(es, "The six stages of a client", "Las seis fases de un cliente"))]);
        for (i, s) in STAGES.into_iter().enumerate() {
            let name = format!("{:<13}", stage_name(s, es));
            let what = fit(state::stage_meaning(s, es), width.saturating_sub(16));
            lines.push(Line::from(vec![format!("{}  ", i + 1).bold().fg(BLUE), name.into(), what.dim()]));
        }
        lines.extend([Line::default(), title(t(es, "Who has to move", "Quién tiene que mover ficha"))]);
        let marks = [
            (who(Who::You, es), t(es, "Nothing moves until you do something.", "No avanza hasta que hagas algo.")),
            (who(Who::Client, es), t(es, "They have to answer.", "Tiene que contestar.")),
            (
                who(Who::Tonight, es),
                t(es, "The AI can go on alone: shiprage night", "La IA puede seguir sola: shiprage night"),
            ),
        ];
        for (mark, text) in marks {
            let gap = 25usize.saturating_sub(mark.width());
            lines.push(Line::from(vec![mark, Span::raw(" ".repeat(gap)), text.into()]));
        }
        lines.extend([Line::default(), title(t(es, "Keys", "Teclas"))]);
        lines.extend(list);
        let more = t(
            es,
            "This screen speaks English and Spanish. More languages are coming soon: press f and ask for yours.",
            "Esta pantalla habla español e inglés. Pronto habrá más idiomas: pulsa f y pide el tuyo.",
        );
        if usize::from(area.height) >= lines.len() + 3 {
            lines.push(Line::default());
            lines.extend(wrap(more, width).into_iter().map(|l| Line::from(l).dim()));
        }
        f.render_widget(Paragraph::new(lines), area);
    }

    /// The changelog of the version that is waiting, as GitHub publishes it.
    fn draw_news(&mut self, f: &mut Frame, area: Rect) {
        let Some(news) = &self.news else { return };
        let es = self.spanish;
        let width = usize::from(area.width).min(84);
        let mut lines = vec![Line::from(format!("shiprage {}", news.version)).bold().fg(BLUE)];
        let have = t(es, "you have", "tienes la");
        lines.push(
            Line::from(format!(
                "{}, {have} {}",
                crate::dossier::date(&news.date, usize::from(es)),
                env!("CARGO_PKG_VERSION")
            ))
            .dim(),
        );
        lines.push(Line::default());
        let head = lines.len() as u16;
        let mut text = Vec::new();
        for l in news.notes.replace("**", "").replace('`', "").lines() {
            let bare = l.trim_start_matches('#').trim();
            if l.starts_with('#') {
                text.push(Line::from(bare.to_string()).bold());
            } else if let Some(item) = bare.strip_prefix("- ").or(bare.strip_prefix("* ")) {
                for (i, part) in wrap(item, width.saturating_sub(4)).into_iter().enumerate() {
                    text.push(Line::from(vec![if i == 0 { "  · ".fg(BLUE) } else { "    ".into() }, part.into()]));
                }
            } else if !bare.is_empty() || text.last().is_some_and(|l: &Line| l.width() > 0) {
                text.extend(wrap(bare, width).into_iter().map(Line::from));
            }
        }
        let [top, body] = Layout::vertical([Constraint::Length(head), Constraint::Fill(1)]).areas(area);
        self.from = self.from.min((text.len() as u16).saturating_sub(body.height));
        f.render_widget(Paragraph::new(lines), top);
        f.render_widget(Paragraph::new(text).scroll((self.from, 0)), body);
    }

    fn draw_support(&self, f: &mut Frame, area: Rect) {
        let es = self.spanish;
        let width = usize::from(area.width).min(84);
        let text = t(
            es,
            "shiprage is free and open. NowRage makes it, a web studio in Spain, and it goes on thanks to the people \
             who use it.",
            "shiprage es gratis y abierto. Lo hace NowRage, un estudio web de España, y sigue adelante gracias a \
             quienes lo usan.",
        );
        // Without room for everything, the reasons go first and the addresses last.
        let height = usize::from(area.height);
        let (intro, why, gaps) = (height >= 11, height >= 15, height >= 18);
        let mut lines = Vec::new();
        if intro {
            lines.extend(wrap(text, width).into_iter().map(Line::from));
            lines.push(Line::default());
        }
        for way in &WAYS {
            let [name, reason] = if es { way.es } else { way.en };
            lines.push(Line::from(vec![way.key.to_string().bold().fg(BLUE), Span::raw("  "), name.bold()]));
            if why {
                lines.push(Line::from(format!("   {}", fit(reason, width.saturating_sub(3)))));
            }
            lines.push(Line::from(format!("   {}", fit(way.shown, width.saturating_sub(3)))).dim());
            if gaps {
                lines.push(Line::default());
            }
        }
        f.render_widget(Paragraph::new(lines), area);
    }

    fn draw_form(&self, f: &mut Frame, area: Rect) {
        let Some(form) = &self.form else { return };
        let width = usize::from(area.width).min(76);
        let (question, hint) = &form.questions[form.at];
        let whose = match form.purpose {
            super::Purpose::New => self.t("New client", "Cliente nuevo").to_string(),
            _ => self.selected().map(|c| c.client.name.clone()).unwrap_or_default(),
        };
        let mut lines = vec![Line::from(whose).dim()];
        if form.questions.len() > 1 {
            let done = "██ ".repeat(form.at + 1);
            let left = "░░ ".repeat(form.questions.len() - form.at - 1);
            let count = format!(" {} / {}", form.at + 1, form.questions.len());
            lines.push(Line::from(vec![done.fg(BLUE), left.dim(), count.into()]));
        }
        lines.push(Line::default());
        lines.extend(wrap(question, width).into_iter().map(|l| Line::from(l).bold()));
        lines.extend(wrap(hint, width).into_iter().map(|l| Line::from(l).dim()));
        lines.push(Line::default());
        // Typed text keeps its spaces, so it is cut by columns instead of by words.
        let mut typed = vec![String::new()];
        for c in form.answers[form.at].chars() {
            if wide(typed.last().map_or("", |l| l)) + 3 >= width {
                typed.push(String::new());
            }
            typed.last_mut().expect("starts with one").push(c);
        }
        let last = typed.len() - 1;
        for (i, l) in typed.into_iter().enumerate() {
            let cursor = if i == last { "█" } else { "" };
            lines.push(Line::from(vec!["│ ".dim(), l.into(), cursor.fg(BLUE)]));
        }
        let hidden = lines.len().saturating_sub(area.height.into());
        f.render_widget(Paragraph::new(lines).scroll((hidden as u16, 0)), area);
    }

    fn draw_foot(&self, f: &mut Frame, area: Rect) {
        let es = self.spanish;
        let width = usize::from(area.width);
        let interview = self.form.as_ref().is_some_and(|f| f.purpose == super::Purpose::Interview);
        let line = if self.form.is_some() {
            keys(
                &[
                    ("enter", t(es, "next", "siguiente")),
                    if interview {
                        ("esc", t(es, "save and leave", "guardar y salir"))
                    } else {
                        ("esc", t(es, "cancel", "cancelar"))
                    },
                    ("↑", t(es, "back", "anterior")),
                ],
                width,
            )
        } else if self.page == Some(Page::Support) {
            keys(
                &[("d b i w", t(es, "open in the browser", "abrir en el navegador")), ("esc", t(es, "back", "volver"))],
                width,
            )
        } else if self.page == Some(Page::News) {
            keys(
                &[
                    ("u", t(es, "install it", "instalar")),
                    ("esc", t(es, "later", "más tarde")),
                    ("↑↓", t(es, "read", "leer")),
                    ("w", t(es, "see it on GitHub", "ver en GitHub")),
                ],
                width,
            )
        } else if self.page.is_some() {
            keys(
                &[
                    ("esc", t(es, "back", "volver")),
                    ("f", t(es, "support, bugs, ideas", "apoyo, errores, ideas")),
                    ("q", t(es, "quit", "salir")),
                ],
                width,
            )
        } else if self.menu.is_some() {
            keys(
                &[
                    ("enter", t(es, "do it", "hacerlo")),
                    ("↑↓", t(es, "choose", "elegir")),
                    ("esc", t(es, "back", "volver")),
                ],
                width,
            )
        } else if self.cards.is_empty() {
            keys(
                &[
                    ("n", t(es, "new client", "cliente nuevo")),
                    ("?", t(es, "help", "ayuda")),
                    ("l", t(es, "español", "english")),
                    ("q", t(es, "quit", "salir")),
                ],
                width,
            )
        } else {
            keys(
                &[
                    ("↑↓", t(es, "choose client", "elegir cliente")),
                    ("enter", t(es, "choose what to do", "elegir qué hacer")),
                    ("?", t(es, "help", "ayuda")),
                    ("q", t(es, "quit", "salir")),
                    ("n", t(es, "new client", "cliente nuevo")),
                    ("l", t(es, "español", "english")),
                ],
                width,
            )
        };
        let tip = if self.form.is_none() && self.page.is_none() && !self.cards.is_empty() {
            t(
                es,
                "You can also just ask Claude Code or Codex: \"how are my clients doing?\"",
                "También puedes preguntarle a Claude Code o a Codex: «¿cómo van mis clientes?»",
            )
        } else {
            ""
        };
        let message = Line::from(fit(&self.message, width)).bold();
        let lines = match (area.height, self.message.is_empty()) {
            (1, false) => vec![message],
            (1, true) => vec![line],
            (_, said) => {
                let tip = Line::from(if wide(tip) <= width { tip } else { "" }).dim();
                vec![
                    if said { tip } else { message },
                    line,
                    credit(width, self.news.as_ref().map(|n| n.version.as_str()), es),
                ]
            }
        };
        f.render_widget(Paragraph::new(lines), area);
    }
}

/// The page inside its margins, and whether the terminal is too small for more than the essentials.
fn page(area: Rect) -> (Rect, bool) {
    let small = area.height < 18 || area.width < 60;
    let margin = if small { Margin::new(1, 0) } else { Margin::new(2, 1) };
    (area.inner(margin), small)
}

/// Who makes this and how to help, always in sight.
fn credit(width: usize, news: Option<&str>, es: bool) -> Line<'static> {
    let long = t(es, " support it, report a bug, share an idea", " apoyar, avisar de un error, proponer una idea");
    let short = t(es, " support, bugs, ideas", " apoyo, errores, ideas");
    let mut by = vec![t(es, "Free, by ", "Gratis, de ").dim(), "NowRage".bold(), " nowrage.net".dim()];
    if let Some(version) = news {
        by.extend([
            Span::raw("   "),
            "u".bold().fg(BLUE),
            format!(" {} {version}", t(es, "new version", "versión nueva")).bold(),
        ]);
    }
    let used: usize = by.iter().map(Span::width).sum::<usize>() + 5;
    let mut spans = by;
    spans.extend([Span::raw("   "), "f".bold().fg(BLUE)]);
    spans.push(if used + wide(long) <= width { long } else { short }.dim());
    Line::from(spans)
}

/// The other way of working.
fn talk(width: usize, es: bool) -> Vec<Line<'static>> {
    let text = t(
        es,
        "Or without this screen: open Claude Code or Codex and say \"a new website for Lola's hair salon\". It is the same \
         work, in the same folders.",
        "O sin esta pantalla: abre Claude Code o Codex y dile «una web nueva para la peluquería de Lola». Es el mismo \
         trabajo, en las mismas carpetas.",
    );
    wrap(text, width).into_iter().map(Line::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_terminal_can_tell_what_waits_for_you() {
        let show = |colours: Colours| {
            let mut buf = Buffer::empty(Rect::new(0, 0, 11, 1));
            buf.set_line(0, 0, &Line::from(who(Who::You, false)), 11);
            colours.apply(&mut buf);
            let cell = &buf[(1, 0)];
            (cell.bg, cell.modifier)
        };
        assert_eq!(show(Colours::Exact), (YELLOW, Modifier::empty()));
        assert_eq!(show(Colours::Few), (Color::Indexed(221), Modifier::empty()));
        assert_eq!(show(Colours::None), (Color::Reset, Modifier::REVERSED));
    }

    #[test]
    fn texts_are_cut_between_words_and_names_with_a_mark() {
        assert_eq!(wrap("uno dos tres", 8), ["uno dos", "tres"]);
        assert_eq!((fit("Quiosco Añil", 12), fit("Quiosco Añil", 9)), ("Quiosco Añil".into(), "Quiosco…".into()));
    }
}
