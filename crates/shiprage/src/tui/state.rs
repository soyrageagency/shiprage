//! What the board says: where each client stands, who has to move, and the words for it. Everything
//! comes from the files in the clients folder.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::Result;

use crate::client::{Client, Stage, Studio};
use crate::interview::{QUESTIONS, document, open_questions};
use crate::night::{Task, task};

/// Written in the client's memory when the user says the demo is on its way.
pub const SENT: &str = "demo sent to the client";
/// Days without an answer before it is worth writing again.
const PATIENCE: i64 = 3;

pub const STAGES: [Stage; 6] =
    [Stage::Interview, Stage::Direction, Stage::Demo, Stage::Build, Stage::Launch, Stage::Live];

pub fn t<'a>(spanish: bool, en: &'a str, es: &'a str) -> &'a str {
    if spanish { es } else { en }
}

pub fn stage_name(stage: Stage, es: bool) -> &'static str {
    match stage {
        Stage::Interview => t(es, "Interview", "Entrevista"),
        Stage::Direction => t(es, "Direction", "Dirección"),
        Stage::Demo => "Demo",
        Stage::Build => t(es, "Build", "Web real"),
        Stage::Launch => t(es, "Launch", "Lanzamiento"),
        Stage::Live => t(es, "Live", "Publicada"),
    }
}

/// What the stage is, for somebody who has never used the board.
pub fn stage_meaning(stage: Stage, es: bool) -> &'static str {
    match stage {
        Stage::Interview => t(es, "Learning what the business needs.", "Saber qué necesita el negocio."),
        Stage::Direction => t(es, "Choosing the idea and the look.", "Elegir la idea y el aspecto."),
        Stage::Demo => t(es, "The client sees it before we build.", "El cliente la ve antes de construir."),
        Stage::Build => t(es, "The complete site, already approved.", "La web completa, ya aprobada."),
        Stage::Launch => t(es, "Last checks before publishing.", "Últimas comprobaciones."),
        Stage::Live => t(es, "Published. People are using it.", "Publicada. Ya la usa la gente."),
    }
}

/// What comes after the step that is missing now.
pub fn after(step: Step, es: bool) -> &'static str {
    match step {
        Step::Interview | Step::Questions(_) => {
            t(es, "Claude makes a demo with those answers.", "Claude hace una demo con esas respuestas.")
        }
        Step::MakeDemo => t(es, "You look at it and send it to the client.", "La miras y se la envías al cliente."),
        Step::ReviewDemo => t(
            es,
            "When the client says yes, press a. Until then the real site is locked.",
            "Cuando el cliente diga que sí, pulsa a. Hasta entonces la web real está bloqueada.",
        ),
        Step::Answer(_) => t(
            es,
            "If they say yes, press a. If they want changes, press c and tell Claude.",
            "Si dice que sí, pulsa a. Si quiere cambios, pulsa c y díselo a Claude.",
        ),
        Step::StartSite | Step::Build => t(
            es,
            "You check the finished site before it is published.",
            "Revisas la web terminada antes de publicarla.",
        ),
        Step::Launch => t(
            es,
            "The client gets the keys, the files and a guide.",
            "El cliente recibe las claves, los archivos y una guía.",
        ),
        Step::Follow => t(es, "Press n when the next client arrives.", "Pulsa n cuando llegue el próximo cliente."),
    }
}

/// The step in a few words, for the list.
pub fn brief(step: Step, es: bool) -> String {
    match step {
        Step::Launch => t(es, "Check it and publish", "Revisar y publicar"),
        Step::ReviewDemo => t(es, "Look at the demo", "Mirar la demo"),
        Step::StartSite => t(es, "Start the real site", "Empezar la web real"),
        Step::Interview => t(es, "Do the interview", "Hacer la entrevista"),
        Step::MakeDemo => t(es, "Make the demo", "Hacer la demo"),
        Step::Build => t(es, "Go on with the site", "Seguir con la web"),
        Step::Answer(_) => t(es, "Has the demo", "Tiene la demo"),
        Step::Questions(1) => t(es, "1 answer missing", "Falta 1 respuesta"),
        Step::Questions(n) if es => return format!("Faltan {n} respuestas"),
        Step::Questions(n) => return format!("{n} answers missing"),
        Step::Follow => t(es, "Nothing pending", "Nada pendiente"),
    }
    .into()
}

/// Who has to move next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Who {
    You,
    /// Work the night shift may do alone.
    Tonight,
    Client,
    Nobody,
}

/// The one thing that is missing now. In the order in which they are worth doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    Launch,
    ReviewDemo,
    /// The client said yes and the real site has not started.
    StartSite,
    Interview,
    MakeDemo,
    Build,
    /// The demo is with the client, and since how many days.
    Answer(i64),
    /// Questions of the interview nobody has answered.
    Questions(usize),
    Follow,
}

pub struct Card {
    pub client: Client,
    pub step: Step,
    pub who: Who,
    /// Days since the record or the memory changed.
    pub days: Option<i64>,
    pub notes: Vec<String>,
    /// Questions left open in the interview, or nothing when it has not started.
    pub open: Option<usize>,
    /// Answers given in this terminal, when nobody has edited the document since.
    pub answers: Option<Vec<String>>,
    /// The demo can be opened in a browser as it is.
    pub demo: Option<PathBuf>,
    /// What the last night shift did here: finished or not, and its own words.
    pub night: Option<(bool, String)>,
}

pub fn cards(studio: &Studio) -> Result<Vec<Card>> {
    let today = crate::today();
    let morning = std::fs::read_to_string(studio.0.join("morning.md")).unwrap_or_default();
    let clients = studio.list()?;
    let mut cards: Vec<Card> = clients.into_iter().map(|c| card(studio, c, &morning, &today)).collect();
    cards.sort_by_key(|c| (c.who, c.step));
    Ok(cards)
}

fn card(studio: &Studio, client: Client, morning: &str, today: &str) -> Card {
    let home = studio.0.join(&client.slug);
    let read = |file: &str| std::fs::read_to_string(home.join(file)).ok();
    let notes: Vec<String> = read("docs/memory.md")
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.strip_prefix("- "))
        .map(str::to_string)
        .collect();
    let ago = |date: &str| Some((days(today)? - days(date)?).max(0));
    let interview = read("docs/interview.md");
    let sent = notes
        .iter()
        .rev()
        .take_while(|n| !n.ends_with("stage: demo"))
        .find(|n| n.ends_with(SENT))
        .and_then(|n| ago(n.get(..10)?));
    let open = open_questions(interview.as_deref());
    let step = match client.stage {
        Stage::Interview | Stage::Direction => match open {
            None => Step::Interview,
            Some(n) if n > 0 && client.stage == Stage::Interview => Step::Questions(n),
            Some(_) => Step::MakeDemo,
        },
        Stage::Demo if client.demo_approved.is_some() => Step::StartSite,
        Stage::Demo => sent.map_or(Step::ReviewDemo, Step::Answer),
        Stage::Build => Step::Build,
        Stage::Launch => Step::Launch,
        Stage::Live => Step::Follow,
    };
    let who = match step {
        Step::Launch | Step::ReviewDemo | Step::Interview => Who::You,
        Step::Answer(_) | Step::Questions(_) => Who::Client,
        Step::Follow => Who::Nobody,
        // The night shift has its own rules, such as never working without an interview.
        Step::StartSite | Step::MakeDemo | Step::Build => match task(studio, &client) {
            Task::Wait(_) => Who::You,
            _ => Who::Tonight,
        },
    };
    let demo = Some(home.join("demo/index.html")).filter(|f| f.is_file() && !home.join("demo/package.json").exists());
    Card {
        open,
        step,
        who,
        days: [Some(client.updated.as_str()), notes.last().and_then(|n| n.get(..10))]
            .into_iter()
            .flatten()
            .filter_map(ago)
            .min(),
        answers: interview.and_then(|text| given(&client.name, &text)),
        demo,
        night: night(morning, &client.name, today),
        notes,
        client,
    }
}

/// Days since 1970 of `2026-05-03`.
fn days(date: &str) -> Option<i64> {
    let mut parts = date.splitn(3, '-').map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (parts.next()??, parts.next()??, parts.next()??);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    Some(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
}

/// What the last night's report says of a client. Yesterday's report is still news; older ones are not.
fn night(morning: &str, name: &str, today: &str) -> Option<(bool, String)> {
    let date = morning.lines().next()?.strip_prefix("# Night of ")?;
    if days(today)? - days(date.trim())? > 1 {
        return None;
    }
    let mut lines = morning.lines().skip_while(|l| l.strip_prefix("## ") != Some(name)).skip(1);
    let result = lines.find(|l| !l.is_empty())?.split(". Log:").next()?;
    let done = result.starts_with("finished,");
    (done || result.starts_with("stopped ")).then(|| (done, result.to_string()))
}

/// The answers in an interview, when the document is exactly what this terminal wrote.
fn given(name: &str, text: &str) -> Option<Vec<String>> {
    let text = &text.replace("\r\n", "\n");
    let body = |t: &str| t.lines().filter(|l| !l.starts_with("Answered by:")).collect::<Vec<_>>().join("\n");
    [true, false].into_iter().find_map(|es| {
        let answers: Vec<String> = QUESTIONS
            .iter()
            .map(|q| {
                let title = format!("**{}**\n\n", if es { q.es } else { q.en });
                let after = text.split_once(&title).map(|(_, rest)| rest).unwrap_or_default();
                after.lines().next().unwrap_or_default().to_string()
            })
            .collect();
        (body(&document(name, &answers, es)) == body(text)).then_some(answers)
    })
}

/// What is missing, said to somebody who is looking at this client.
pub fn todo(card: &Card, es: bool) -> String {
    let tonight = card.who == Who::Tonight;
    match card.step {
        Step::Launch => t(es, "Check the site and publish it.", "Revisa la web y publícala."),
        Step::ReviewDemo => t(
            es,
            "The demo is ready. Look at it, then send it to the client.",
            "La demo está lista. Mírala y envíasela al cliente.",
        ),
        Step::StartSite if tonight => t(
            es,
            "The client said yes. The real site can be built now or tonight.",
            "El cliente ha dicho que sí. La web real se puede hacer ahora o esta noche.",
        ),
        Step::StartSite => t(
            es,
            "The client said yes. Start the real site with Claude.",
            "El cliente ha dicho que sí. Empieza la web real con Claude.",
        ),
        Step::Interview => t(
            es,
            "Tell us about the business: ten short questions.",
            "Cuéntanos cómo es el negocio: diez preguntas cortas.",
        ),
        Step::MakeDemo => t(
            es,
            "Nothing is missing for the demo. It can be made now or tonight.",
            "No falta nada para la demo. Se puede hacer ahora o esta noche.",
        ),
        Step::Build if tonight => t(
            es,
            "The real site is under way. It can go on now or tonight.",
            "La web real está en marcha. Se puede seguir ahora o esta noche.",
        ),
        Step::Build => {
            t(es, "The real site is under way. Go on with Claude.", "La web real está en marcha. Sigue con Claude.")
        }
        Step::Answer(0) => t(es, "The client got the demo today.", "El cliente ha recibido la demo hoy."),
        Step::Answer(1) => {
            t(es, "The client has had the demo since yesterday.", "El cliente tiene la demo desde ayer.")
        }
        Step::Answer(n) => {
            let ask = if n >= PATIENCE { t(es, " Write to them.", " Escríbele.") } else { "" };
            return match es {
                true => format!("El cliente tiene la demo desde hace {n} días.{ask}"),
                false => format!("The client has had the demo for {n} days.{ask}"),
            };
        }
        Step::Questions(1) => {
            t(es, "One answer is missing. Ask the client for it.", "Falta una respuesta. Pídesela al cliente.")
        }
        Step::Questions(n) => {
            return match es {
                true => format!("Faltan {n} respuestas. Pídeselas al cliente."),
                false => format!("{n} answers are missing. Ask the client for them."),
            };
        }
        Step::Follow => t(
            es,
            "The site is live. Handoff and follow-up remain.",
            "La web está publicada. Queda la entrega y el seguimiento.",
        ),
    }
    .into()
}

/// The one thing to do now. The first card is the one that matters most.
pub fn suggestion(cards: &[Card], es: bool) -> String {
    let Some(card) = cards.first() else {
        return t(es, "Press n to open your first client.", "Pulsa n para abrir tu primer cliente.").into();
    };
    let name = &card.client.name;
    match (card.step, es) {
        (Step::Launch, true) => format!("la web de {name} está lista para que la revises y la publiques."),
        (Step::Launch, false) => format!("the {name} site is ready for you to check and publish."),
        (Step::ReviewDemo, true) => format!("{name} espera tu visto bueno a la demo."),
        (Step::ReviewDemo, false) => format!("the {name} demo is waiting for your approval."),
        (Step::StartSite, true) => format!("{name} dijo que sí a la demo. Toca hacer la web real."),
        (Step::StartSite, false) => format!("{name} said yes to the demo. Time for the real site."),
        (Step::Interview, true) => format!("empieza la entrevista de {name}. Son diez preguntas."),
        (Step::Interview, false) => format!("start the {name} interview. It is ten questions."),
        (Step::MakeDemo, true) => format!("ya se puede hacer la demo de {name}."),
        (Step::MakeDemo, false) => format!("the {name} demo can be made."),
        (Step::Build, true) => format!("sigue con la web de {name}."),
        (Step::Build, false) => format!("go on with the {name} site."),
        (Step::Answer(n), true) if n >= PATIENCE => {
            format!("escribe a {name}. Tiene la demo desde hace {n} días.")
        }
        (Step::Answer(n), false) if n >= PATIENCE => format!("write to {name}. They have had the demo for {n} days."),
        (Step::Answer(_), true) => format!("nada urgente. {name} tiene la demo y te contestará."),
        (Step::Answer(_), false) => format!("nothing urgent. {name} has the demo."),
        (Step::Questions(1), true) => format!("pide a {name} la respuesta que falta."),
        (Step::Questions(1), false) => format!("ask {name} for the answer that is missing."),
        (Step::Questions(n), true) => format!("pide a {name} las {n} respuestas que faltan."),
        (Step::Questions(n), false) => format!("ask {name} for the {n} answers that are missing."),
        (Step::Follow, true) => "todo está publicado. Pulsa n cuando llegue el próximo cliente.".into(),
        (Step::Follow, false) => "everything is live. Press n when the next client arrives.".into(),
    }
}

/// `Uno, Dos y Tres`.
fn join<S: AsRef<str>>(parts: &[S], es: bool) -> String {
    let parts: Vec<&str> = parts.iter().map(AsRef::as_ref).collect();
    match parts.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} {} {last}", rest.join(", "), t(es, "and", "y")),
        _ => parts.concat(),
    }
}

/// What the night shift did, or nothing when there is no recent report.
pub fn night_news(cards: &[Card], es: bool) -> Option<String> {
    let names = |done: bool| {
        let all = cards.iter().filter(|c| c.night.as_ref().is_some_and(|n| n.0 == done));
        all.map(|c| c.client.name.as_str()).collect::<Vec<_>>()
    };
    let list = |names: Vec<&str>| join(&names, es);
    let (done, half) = (names(true), names(false));
    let mut o = String::new();
    if !done.is_empty() {
        o = format!("{} {}.", t(es, "Last night's work finished:", "Trabajo de anoche, terminado:"), list(done));
    }
    if !half.is_empty() {
        let half = format!("{} {}.", t(es, "Left halfway last night:", "Anoche quedó a medias:"), list(half));
        o = if o.is_empty() { half } else { format!("{o} {half}") };
    }
    (!o.is_empty()).then_some(o)
}

pub fn greeting(name: Option<&str>, hour: Option<u8>, new: bool, es: bool) -> String {
    let name = name.map(|n| format!(", {n}")).unwrap_or_default();
    let time = match hour {
        None => "",
        Some(6..=11) => t(es, " Good morning.", " Buenos días."),
        Some(12) => t(es, " Good afternoon.", " Buenos días."),
        Some(13..=17) => t(es, " Good afternoon.", " Buenas tardes."),
        Some(18..=20) => t(es, " Good evening.", " Buenas tardes."),
        Some(_) => t(es, " Good evening.", " Buenas noches."),
    };
    match new {
        true => format!("{}{name}.{time}", t(es, "Hello", "Hola")),
        false => format!("{}{name}.{time}", t(es, "Hello again", "Hola de nuevo")),
    }
}

/// The name to greet, from the name of the account. Accounts of machines are not people.
pub fn person(account: &str) -> Option<String> {
    let first = account.split(['.', '_', '@', ' ', '\\']).find(|p| !p.is_empty())?;
    let machine = ["user", "usuario", "admin", "administrator", "administrador", "root", "ubuntu", "debian", "runner"];
    if machine.contains(&first.to_lowercase().as_str()) || !first.chars().any(char::is_alphabetic) {
        return None;
    }
    let mut letters = first.chars();
    letters.next().map(|c| c.to_uppercase().chain(letters).collect())
}

fn ask(program: &str, args: &[&str]) -> Option<String> {
    let done = Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    Some(String::from_utf8_lossy(&done.stdout).into_owned())
}

/// Local hour. The standard library only knows UTC, so the system is asked.
pub fn hour() -> Option<u8> {
    let text = if cfg!(windows) { ask("cmd", &["/C", "echo %TIME%"]) } else { ask("date", &["+%H"]) }?;
    text.trim().split([':', '.']).next()?.trim().parse().ok().filter(|h| *h < 24)
}

/// Whether to start in Spanish. Windows rarely sets `LANG`; its own setting is read instead.
pub fn spanish() -> bool {
    let set = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()));
    match set {
        Some(language) => language.starts_with("es"),
        None if cfg!(windows) => ask("reg", &["query", r"HKCU\Control Panel\International", "/v", "LocaleName"])
            .is_some_and(|text| text.split_whitespace().last().is_some_and(|l| l.starts_with("es"))),
        None => false,
    }
}

pub fn ago(days: i64, es: bool) -> String {
    match days {
        0 => t(es, "today", "hoy").into(),
        1 => t(es, "yesterday", "ayer").into(),
        n if es => format!("hace {n} días"),
        n => format!("{n} days ago"),
    }
}

/// A line of the memory as a person would say it: `30 dic  Fase: Demo`.
pub fn note(line: &str, es: bool) -> (String, String) {
    let Some((date, text)) = line.split_once(": ").filter(|(d, _)| days(d).is_some()) else {
        return (String::new(), line.into());
    };
    let months =
        t(es, "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec", "ene feb mar abr may jun jul ago sep oct nov dic");
    let month = date[5..7].parse::<usize>().ok().and_then(|m| months.split(' ').nth(m.checked_sub(1)?));
    let when = format!("{} {}", date[8..].trim_start_matches('0'), month.unwrap_or_default());
    let stage = |s: &str| STAGES.into_iter().find(|x| format!("{x:?}").eq_ignore_ascii_case(s));
    let text = if text == "project opened" {
        t(es, "Client opened", "Cliente abierto").into()
    } else if text == SENT {
        t(es, "Demo sent to the client", "Demo enviada al cliente").into()
    } else if let Some(s) = text.strip_prefix("stage: ").and_then(stage) {
        format!("{} {}", t(es, "Moved to", "Pasa a"), stage_name(s, es))
    } else if let Some(who) = text.strip_prefix("demo approved by ") {
        format!("{} {who}", t(es, "Demo approved by", "Demo aprobada por"))
    } else {
        text.into()
    };
    (when, text)
}

pub struct Action {
    pub key: char,
    pub label: String,
    /// What it is for, in a few words beside the label.
    pub short: &'static str,
    /// What happens when it is chosen.
    pub hint: &'static str,
}

/// What makes sense for this client now, the best first.
pub fn actions(card: &Card, es: bool) -> Vec<Action> {
    let action = |key: char, label: &str, hint| {
        let short = match key {
            'c' => t(es, "Claude Code, with this client loaded", "Claude Code, con este cliente cargado"),
            's' => t(es, "goes to the next stage", "pasa a la fase siguiente"),
            'a' => t(es, "unlocks the real site", "desbloquea la web real"),
            'i' => t(es, "ten short questions", "diez preguntas cortas"),
            'e' => t(es, "notes the date", "apunta la fecha"),
            'm' => t(es, "Claude reads it next time", "Claude la lee la próxima vez"),
            _ if card.demo.is_some() => t(es, "in your browser", "en tu navegador"),
            _ => t(es, "everything is in there", "ahí está todo"),
        };
        Action { key, label: label.into(), short, hint }
    };
    let claude = |en, es_| {
        action(
            'c',
            t(es, en, es_),
            t(
                es,
                "Opens Claude Code with this client loaded. When you leave it you come back here.",
                "Abre Claude Code con este cliente cargado. Al salir vuelves aquí.",
            ),
        )
    };
    let next = |en, es_| {
        action(
            's',
            t(es, en, es_),
            t(es, "Moves the client to the next stage.", "Pasa el cliente a la fase siguiente."),
        )
    };
    let yes = || {
        action(
            'a',
            t(es, "The client said yes", "El cliente ha dicho que sí"),
            t(
                es,
                "Records who approved the demo and where. It unlocks the real site.",
                "Apunta quién aprobó la demo y dónde lo dijo. Así se desbloquea la web real.",
            ),
        )
    };
    let open = || match &card.demo {
        Some(_) => action(
            'o',
            t(es, "Look at the demo", "Ver la demo"),
            t(es, "Opens it in your browser.", "La abre en tu navegador."),
        ),
        None => action(
            'o',
            t(es, "Open the client's folder", "Abrir la carpeta del cliente"),
            t(es, "Everything about this client is in there.", "Todo lo de este cliente está ahí."),
        ),
    };
    let mut all = match card.step {
        Step::Interview => vec![
            action(
                'i',
                t(es, "Answer the interview here", "Responder la entrevista aquí"),
                t(
                    es,
                    "Ten questions. Leave blank what you don't know: it is kept to ask the client.",
                    "Diez preguntas. Lo que no sepas, déjalo en blanco: queda para preguntárselo al cliente.",
                ),
            ),
            claude("Do the interview with Claude", "Hacer la entrevista con Claude"),
        ],
        Step::Questions(_) => {
            let mut all = vec![claude("Settle the open questions with Claude", "Cerrar las preguntas con Claude")];
            if card.answers.is_some() {
                let here = action(
                    'i',
                    t(es, "Fill in the missing answers", "Completar las respuestas que faltan"),
                    t(es, "What you already answered is kept.", "Lo que ya respondiste se conserva."),
                );
                all.insert(0, here);
            }
            all
        }
        Step::MakeDemo if card.client.stage == Stage::Interview => vec![
            claude("Make the demo with Claude", "Hacer la demo con Claude"),
            next("Move on to the direction", "Pasar a la dirección"),
        ],
        Step::MakeDemo => vec![
            claude("Make the demo with Claude", "Hacer la demo con Claude"),
            next("The demo is already made", "La demo ya está hecha"),
        ],
        Step::ReviewDemo => {
            let sent = action(
                'e',
                t(es, "I have sent it to the client", "Ya se la he enviado al cliente"),
                t(
                    es,
                    "Notes the date, so you know how long they take to answer.",
                    "Apunta la fecha, para saber cuánto tarda en contestar.",
                ),
            );
            let mut all = vec![sent, yes()];
            match card.demo {
                Some(_) => {
                    all.insert(0, open());
                    all.push(claude("Ask Claude for changes", "Pedir cambios a Claude"));
                }
                None => all.insert(0, claude("See the demo with Claude", "Ver la demo con Claude")),
            }
            all
        }
        Step::Answer(_) => vec![yes(), claude("Ask Claude for changes", "Pedir cambios a Claude")],
        Step::StartSite => vec![
            claude("Start the real site with Claude", "Empezar la web real con Claude"),
            next("The real site has started", "La web real ya está empezada"),
        ],
        Step::Build => vec![
            claude("Go on with the site in Claude", "Seguir con la web en Claude"),
            next("The site is finished", "La web está terminada"),
        ],
        Step::Launch => vec![
            claude("Check it and launch with Claude", "Revisarla y publicarla con Claude"),
            next("It is already published", "Ya está publicada"),
        ],
        Step::Follow => vec![claude("Handoff and follow-up with Claude", "Entrega y seguimiento con Claude")],
    };
    all.push(action(
        'm',
        t(es, "Write a note", "Apuntar una nota"),
        t(
            es,
            "A taste, a promise, a correction. Claude reads it next time.",
            "Un gusto, una promesa, una corrección. Claude la lee la próxima vez.",
        ),
    ));
    if !all.iter().any(|a| a.key == 'o') {
        all.push(open());
    }
    all
}

/// Opens a file or a folder with the program the system uses for it.
pub fn open(path: &Path) -> Result<()> {
    let path = crate::pack::print::plain(&std::fs::canonicalize(path)?);
    let mut command = Command::new(if cfg!(windows) { "explorer" } else { OPENER });
    launch(command.arg(path))
}

/// Opens an address in the browser. Explorer mistakes some addresses for folders, so it is not used.
pub fn browse(url: &str) -> Result<()> {
    if cfg!(windows) {
        return launch(Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]));
    }
    launch(Command::new(OPENER).arg(url))
}

const OPENER: &str = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };

fn launch(command: &mut Command) -> Result<()> {
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    Ok(())
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub fn studio(name: &str) -> Studio {
        let root = std::env::temp_dir().join(format!("shiprage-test-tui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        Studio(root)
    }

    fn only(s: &Studio) -> Card {
        cards(s).unwrap().remove(0)
    }

    fn keys(card: &Card) -> String {
        actions(card, true).iter().map(|a| a.key).collect()
    }

    #[test]
    fn a_client_asks_for_the_right_thing_at_every_step() {
        let s = studio("steps");
        let slug = s.create("Peluquería Lola", "es").unwrap().slug;
        let interview = s.0.join(&slug).join("docs/interview.md");
        let expect = |step, who, first: char| {
            let card = only(&s);
            assert_eq!((card.step, card.who), (step, who));
            assert!(keys(&card).starts_with(first), "{step:?}: {}", keys(&card));
            // The board and the night shift never disagree about what can be done tonight.
            assert_eq!(who == Who::Tonight, !matches!(task(&s, &card.client), Task::Wait(_)));
        };
        expect(Step::Interview, Who::You, 'i');
        std::fs::write(&interview, document("Peluquería Lola", &["Barrio".into()], true)).unwrap();
        expect(Step::Questions(9), Who::Client, 'i');
        assert_eq!(suggestion(&cards(&s).unwrap(), true), "pide a Peluquería Lola las 9 respuestas que faltan.");
        std::fs::write(&interview, "# Lola\n\nCerrada.\n").unwrap();
        expect(Step::MakeDemo, Who::Tonight, 'c');

        s.stage(&slug, Stage::Demo).unwrap();
        expect(Step::ReviewDemo, Who::You, 'c');
        assert_eq!(suggestion(&cards(&s).unwrap(), true), "Peluquería Lola espera tu visto bueno a la demo.");
        std::fs::write(s.0.join(&slug).join("demo/index.html"), "").unwrap();
        expect(Step::ReviewDemo, Who::You, 'o');
        s.note(&slug, SENT).unwrap();
        expect(Step::Answer(0), Who::Client, 'a');
        // A new demo has to be looked at again.
        s.stage(&slug, Stage::Direction).unwrap();
        s.stage(&slug, Stage::Demo).unwrap();
        expect(Step::ReviewDemo, Who::You, 'o');

        s.approve(&slug, "Lola", "WhatsApp").unwrap();
        expect(Step::StartSite, Who::Tonight, 'c');
        s.stage(&slug, Stage::Build).unwrap();
        expect(Step::Build, Who::Tonight, 'c');
        s.stage(&slug, Stage::Launch).unwrap();
        expect(Step::Launch, Who::You, 'c');
        s.stage(&slug, Stage::Live).unwrap();
        expect(Step::Follow, Who::Nobody, 'c');
        assert!(!keys(&only(&s)).contains('s'), "there is no stage after live");
        std::fs::remove_dir_all(&s.0).unwrap();
    }

    #[test]
    fn the_real_site_is_not_offered_before_the_client_says_yes() {
        let s = studio("locked");
        let slug = s.create("Onda", "es").unwrap().slug;
        s.stage(&slug, Stage::Demo).unwrap();
        assert!(!keys(&only(&s)).contains('s'));
        s.note(&slug, SENT).unwrap();
        assert!(!keys(&only(&s)).contains('s'));
        std::fs::remove_dir_all(&s.0).unwrap();
    }

    #[test]
    fn what_waits_for_you_comes_first() {
        let s = studio("order");
        for (name, stage) in [("Uno", Stage::Interview), ("Dos", Stage::Demo), ("Tres", Stage::Demo)] {
            let slug = s.create(name, "es").unwrap().slug;
            s.stage(&slug, stage).unwrap();
        }
        s.note("tres", SENT).unwrap();
        let cards = cards(&s).unwrap();
        let names: Vec<_> = cards.iter().map(|c| c.client.name.as_str()).collect();
        assert_eq!(names, ["Dos", "Uno", "Tres"]);
        std::fs::remove_dir_all(&s.0).unwrap();
    }

    #[test]
    fn greets_a_person_at_the_right_hour() {
        assert_eq!(greeting(Some("Marta"), Some(9), false, true), "Hola de nuevo, Marta. Buenos días.");
        assert_eq!(greeting(Some("Marta"), Some(23), false, false), "Hello again, Marta. Good evening.");
        assert_eq!(greeting(None, Some(2), false, true), "Hola de nuevo. Buenas noches.");
        assert_eq!(greeting(None, None, true, true), "Hola.");
        assert_eq!(person("marta.gil").as_deref(), Some("Marta"));
        assert_eq!(person("SoyRage").as_deref(), Some("SoyRage"));
        assert_eq!((person("root"), person("Administrador"), person("")), (None, None, None));
        assert!(hour().is_none_or(|h| h < 24));
    }

    #[test]
    fn only_a_recent_night_is_news() {
        let report = |date: &str| {
            format!(
                "# Night of {date}\n\n## Onda\n\nNot touched: no interview yet.\n\n## Grapa\n\nfinished, 43 min. Log: `x`\n"
            )
        };
        let on = |date, name| night(&report(date), name, "2026-03-01");
        assert_eq!(on("2026-02-28", "Grapa"), Some((true, "finished, 43 min".into())));
        assert_eq!(on("2026-02-28", "Onda"), None);
        assert_eq!(on("2026-02-27", "Grapa"), None);
        assert_eq!(on("2026-03-01", "Nadie"), None);
        assert_eq!(days("1970-01-01"), Some(0));
        assert_eq!(days("2024-03-01").zip(days("2024-02-28")).map(|(a, b)| a - b), Some(2));
        assert_eq!(days("soon"), None);
    }

    #[test]
    fn an_interview_edited_by_somebody_else_is_not_overwritten() {
        let mut answers = vec![String::new(); QUESTIONS.len()];
        answers[2] = "Shopify, 40 productos".into();
        let text = document("Onda", &answers, true);
        assert_eq!(given("Onda", &text), Some(answers));
        assert!(given("Onda", &text.replace('\n', "\r\n")).is_some());
        assert_eq!(given("Onda", &format!("{text}\n## Decisions\n")), None);
    }

    #[test]
    fn the_memory_reads_like_a_diary() {
        assert_eq!(note("2026-05-03: stage: build", true), ("3 may".into(), "Pasa a Web real".into()));
        assert_eq!(note("2026-12-30: prefiere verde", false), ("30 Dec".into(), "prefiere verde".into()));
        assert_eq!(note("sin fecha: algo", true), (String::new(), "sin fecha: algo".into()));
    }
}
