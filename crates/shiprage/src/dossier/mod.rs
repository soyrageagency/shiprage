//! The technical document as a PDF: PROJECT.md, the security plan and the operating guide in one file the
//! client can keep, print or hand to another developer.

mod facts;
mod icons;

use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use crate::pack::brand::Brand;
use crate::pack::color::Rgb;

/// In reading order, with the icon of the chapter. Only the first is required.
const PARTS: [(&str, &str); 3] =
    [("PROJECT.md", "about"), ("docs/security.md", "shield"), ("docs/operations.md", "server")];

/// Beginnings of a cell that says something is not checked yet.
const PENDING: [&str; 6] = ["pending", "pendiente", "en attente", "ausstehend", "in attesa", "pendente"];

const MONTHS: [&str; 6] = [
    "January February March April May June July August September October November December",
    "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre",
    "janvier février mars avril mai juin juillet août septembre octobre novembre décembre",
    "Januar Februar März April Mai Juni Juli August September Oktober November Dezember",
    "gennaio febbraio marzo aprile maggio giugno luglio agosto settembre ottobre novembre dicembre",
    "janeiro fevereiro março abril maio junho julho agosto setembro outubro novembro dezembro",
];

const LANGUAGES: [&str; 6] = ["en", "es", "fr", "de", "it", "pt"];

/// The page is printed from a file, and its text comes from the project: nothing in it may run or load.
const POLICY: &str = "<meta http-equiv=\"Content-Security-Policy\" \
    content=\"default-src 'none'; img-src data:; font-src data:; style-src 'unsafe-inline'\">";

const MARK: &str = include_str!("nowrage.svg");
const STYLE: &str = include_str!("style.css");

/// How the document looks. The contents are the same in all of them.
#[derive(Clone, Copy, PartialEq, Debug, clap::ValueEnum, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// Large areas of the client's colour
    Poster,
    /// White paper, big headlines, text in columns
    Magazine,
    /// A technical drawing, with grid and title block
    Blueprint,
    /// A reference book, with titles in the margin
    Index,
    /// Tabs and soft cards
    Folder,
}

impl Style {
    /// A project always gets the same one, and two clients of the same studio rarely do.
    fn of(name: &str) -> Self {
        const ALL: [Style; 5] = [Style::Poster, Style::Magazine, Style::Blueprint, Style::Index, Style::Folder];
        let sum = name.bytes().fold(7u32, |sum, b| sum.wrapping_mul(31).wrapping_add(b.into()));
        ALL[sum as usize % ALL.len()]
    }

    fn css(self) -> &'static str {
        match self {
            Style::Poster => "",
            Style::Magazine => include_str!("styles/magazine.css"),
            Style::Blueprint => include_str!("styles/blueprint.css"),
            Style::Index => include_str!("styles/index.css"),
            Style::Folder => include_str!("styles/folder.css"),
        }
    }
}

/// The client's own typefaces, from their files or from the ones installed on this computer.
fn fonts(brand: &Brand) -> String {
    let mut out = String::new();
    for (name, font) in [("display", brand.display()), ("text", brand.body())] {
        let family = font.family.replace(['"', '\\', '<'], "");
        let files: Vec<&Path> = font.files.iter().map(|f| f.as_path()).collect();
        let found = crate::pack::render::webfont(&font.family, &files);
        if found.is_empty() {
            eprintln!(
                "warning: `{family}` is not installed and has no `files` in brand.json; a system font takes its place"
            );
        }
        for (weights, data) in found {
            let _ = write!(
                out,
                "@font-face{{font-family:\"client-{name}\";font-weight:{weights};src:url(data:font/sfnt;base64,{})}}",
                STANDARD.encode(data)
            );
        }
        let stack = format!("\"client-{name}\",\"{family}\"");
        let _ = write!(out, ":root{{--{name}:{stack},var(--sans)}}");
        if name == "text" {
            let _ = write!(
                out,
                "@page{{@bottom-left{{font-family:{stack},Arial}}@bottom-center{{font-family:{stack},Arial}}\
                 @bottom-right{{font-family:{stack},Arial}}}}"
            );
        }
    }
    out
}

/// Titles and table heads that `shiprage map` writes in English, for readers of other languages.
/// In order: en, es, fr, de, it, pt.
const LABELS: [[&str; 6]; 46] = [
    ["Created", "Creado", "Créé le", "Erstellt", "Creato", "Criado"],
    ["Last edited", "Última edición", "Dernière modification", "Zuletzt geändert", "Ultima modifica", "Última edição"],
    ["Version", "Versión", "Version", "Version", "Versione", "Versão"],
    ["Prepared by", "Preparado por", "Préparé par", "Erstellt von", "Preparato da", "Preparado por"],
    ["Servers", "Servidores", "Serveurs", "Server", "Server", "Servidores"],
    ["Database", "Base de datos", "Base de données", "Datenbank", "Database", "Base de dados"],
    ["Routes of the API", "Rutas de la API", "Routes de l’API", "Routen der API", "Rotte dell’API", "Rotas da API"],
    [
        "Settings and secrets",
        "Ajustes y claves",
        "Réglages et secrets",
        "Einstellungen und Schlüssel",
        "Impostazioni e segreti",
        "Definições e chaves",
    ],
    [
        "Automatic checks",
        "Pruebas automáticas",
        "Tests automatiques",
        "Automatische Tests",
        "Test automatici",
        "Testes automáticos",
    ],
    [
        "History of changes",
        "Historial de cambios",
        "Historique des changements",
        "Änderungsverlauf",
        "Cronologia delle modifiche",
        "Histórico de alterações",
    ],
    ["The project", "El proyecto", "Le projet", "Das Projekt", "Il progetto", "O projeto"],
    ["Visitor", "Visitante", "Visiteur", "Besucher", "Visitatore", "Visitante"],
    ["personal data", "dato personal", "donnée personnelle", "personenbezogen", "dato personale", "dado pessoal"],
    ["checked", "comprobadas", "vérifiées", "geprüft", "verificate", "verificadas"],
    ["pending", "pendientes", "en attente", "ausstehend", "in attesa", "pendentes"],
    ["libraries", "librerías", "bibliothèques", "Bibliotheken", "librerie", "bibliotecas"],
    [
        "automatic checks",
        "pruebas automáticas",
        "tests automatiques",
        "automatische Tests",
        "test automatici",
        "testes automáticos",
    ],
    ["tables", "tablas", "tables", "Tabellen", "tabelle", "tabelas"],
    ["containers", "contenedores", "conteneurs", "Container", "container", "contentores"],
    [
        "Reached from the internet",
        "Se entra desde internet",
        "Accessible depuis Internet",
        "Aus dem Internet erreichbar",
        "Raggiungibile da Internet",
        "Acessível pela Internet",
    ],
    [
        "Closed to the internet",
        "Cerrado a internet",
        "Fermé à Internet",
        "Vom Internet getrennt",
        "Chiuso a Internet",
        "Fechado à Internet",
    ],
    [
        "built by this project",
        "creado en este proyecto",
        "construit par ce projet",
        "aus diesem Projekt gebaut",
        "creato in questo progetto",
        "criado neste projeto",
    ],
    [
        "The values are not in this document. They are kept in the .env file of the server.",
        "Los valores no están en este documento. Se guardan en el archivo .env del servidor.",
        "Les valeurs ne figurent pas dans ce document. Elles sont dans le fichier .env du serveur.",
        "Die Werte stehen nicht in diesem Dokument. Sie liegen in der Datei .env des Servers.",
        "I valori non sono in questo documento. Si trovano nel file .env del server.",
        "Os valores não estão neste documento. Ficam no ficheiro .env do servidor.",
    ],
    [
        "Technical document",
        "Documento técnico",
        "Document technique",
        "Technische Dokumentation",
        "Documento tecnico",
        "Documento técnico",
    ],
    [
        "Made with shiprage, a free tool by NowRage",
        "Hecho con shiprage, una herramienta gratuita de NowRage",
        "Réalisé avec shiprage, un outil gratuit de NowRage",
        "Erstellt mit shiprage, einem kostenlosen Werkzeug von NowRage",
        "Realizzato con shiprage, uno strumento gratuito di NowRage",
        "Feito com shiprage, uma ferramenta gratuita da NowRage",
    ],
    [
        "Websites, online shops, bookings and custom software. We can also review a project like this one.",
        "Webs, tiendas en línea, reservas y programas a medida. También revisamos proyectos como este.",
        "Sites web, boutiques en ligne, réservations et logiciels sur mesure. Nous révisons aussi des projets comme celui-ci.",
        "Websites, Onlineshops, Buchungen und individuelle Software. Wir prüfen auch Projekte wie dieses.",
        "Siti web, negozi online, prenotazioni e software su misura. Revisioniamo anche progetti come questo.",
        "Sites, lojas online, reservas e software à medida. Também revemos projetos como este.",
    ],
    [
        "Build record",
        "Registro de creación",
        "Registre de création",
        "Erstellungsnachweis",
        "Registro di creazione",
        "Registo de criação",
    ],
    ["What this is", "Qué es", "Ce que c’est", "Worum es geht", "Che cos’è", "O que é"],
    ["Stack", "Tecnología", "Technologies", "Technik", "Tecnologie", "Tecnologia"],
    ["Commands", "Órdenes", "Commandes", "Befehle", "Comandi", "Comandos"],
    ["Structure", "Carpetas", "Dossiers", "Ordner", "Cartelle", "Pastas"],
    ["How it works", "Cómo funciona", "Fonctionnement", "Funktionsweise", "Come funziona", "Como funciona"],
    [
        "Design system",
        "Sistema de diseño",
        "Système graphique",
        "Gestaltungssystem",
        "Sistema grafico",
        "Sistema de design",
    ],
    ["Decisions", "Decisiones", "Décisions", "Entscheidungen", "Decisioni", "Decisões"],
    [
        "Rules for changes",
        "Reglas para los cambios",
        "Règles de modification",
        "Regeln für Änderungen",
        "Regole per le modifiche",
        "Regras para alterações",
    ],
    [
        "Common tasks",
        "Tareas habituales",
        "Tâches courantes",
        "Häufige Aufgaben",
        "Operazioni frequenti",
        "Tarefas comuns",
    ],
    ["Library", "Librería", "Bibliothèque", "Bibliothek", "Libreria", "Biblioteca"],
    ["Used for", "Para qué", "Utilité", "Zweck", "A cosa serve", "Para que serve"],
    ["Command", "Orden", "Commande", "Befehl", "Comando", "Comando"],
    ["What it does", "Qué hace", "Ce qu’elle fait", "Wirkung", "Cosa fa", "O que faz"],
    ["Folder", "Carpeta", "Dossier", "Ordner", "Cartella", "Pasta"],
    ["Contents", "Contenido", "Contenu", "Inhalt", "Contenuto", "Conteúdo"],
    ["Date", "Fecha", "Date", "Datum", "Data", "Data"],
    ["Decision", "Decisión", "Décision", "Entscheidung", "Decisione", "Decisão"],
    ["Reason", "Motivo", "Raison", "Grund", "Motivo", "Motivo"],
    ["Rejected", "Descartado", "Écarté", "Verworfen", "Scartato", "Rejeitado"],
];

fn column(lang: &str) -> usize {
    LANGUAGES.iter().position(|l| lang.starts_with(l)).unwrap_or(0)
}

fn label(text: &str, lang: usize) -> &str {
    LABELS.iter().find(|row| row[0] == text).map_or(text, |row| row[lang])
}

/// `2026-12-30` as people write it. Anything else stays as it is.
pub(crate) fn date(iso: &str, lang: usize) -> String {
    let parts: Vec<usize> = iso.split('-').filter_map(|p| p.parse().ok()).collect();
    let [year, month @ 1..=12, day] = parts[..] else { return escape(iso) };
    let month = MONTHS[lang].split(' ').nth(month - 1).unwrap_or_default();
    match lang {
        1 | 5 => format!("{day} de {month} de {year}"),
        3 => format!("{day}. {month} {year}"),
        _ => format!("{day} {month} {year}"),
    }
}

/// The sections of the document as they are written: each one is listed in the contents.
#[derive(Default)]
struct Book {
    contents: String,
    body: String,
    part: usize,
    section: usize,
}

impl Book {
    fn part(&mut self, icon: &str, name: &str) {
        if self.part > 0 {
            self.contents.push_str("</ol></li>");
            self.body.push_str("</section>");
        }
        (self.part, self.section) = (self.part + 1, 0);
        let (n, icon) = (self.part, icons::icon(icon));
        let _ = write!(self.contents, "<li><a href=\"#p{n}\">{icon}<b>{name}</b></a><ol>");
        let _ = write!(self.body, "<section><h1 id=\"p{n}\">{icon}<span>{name}</span></h1>");
    }

    fn section(&mut self, icon: &str, name: &str) {
        self.section += 1;
        let (id, icon) = (format!("p{}-{}", self.part, self.section), icons::icon(icon));
        let number = format!("{}.{}", self.part, self.section);
        let _ = write!(self.contents, "<li><a href=\"#{id}\"><i>{number}</i>{name}</a></li>");
        let _ = write!(self.body, "<h2 id=\"{id}\">{icon}<span>{name}</span><i>{number}</i></h2>");
    }

    /// A chapter written by a person. `after` adds what the engine knows once a section ends.
    fn write(&mut self, text: &str, lang: usize, mut after: impl FnMut(&mut Self, &str)) {
        let mut raw = String::new();
        for section in sections(text) {
            if !section.title.is_empty() {
                after(self, &raw);
                raw.clone_from(&section.title);
                let icon = section.icon.as_deref().unwrap_or(icons::section(&raw));
                self.section(icon, &escape(label(&raw, lang)));
            }
            let _ =
                write!(self.body, "<div class=\"{}\">{}</div>", icons::section(&raw), html(&section.text, &raw, lang));
        }
        after(self, &raw);
    }
}

struct Section {
    title: String,
    /// From a comment such as `<!-- icon: backup -->`, which GitHub does not show.
    icon: Option<String>,
    text: String,
}

fn sections(text: &str) -> Vec<Section> {
    let mut out = vec![Section { title: String::new(), icon: None, text: String::new() }];
    let mut code = false;
    for line in text.lines() {
        code ^= line.trim_start().starts_with("```");
        if !code && let Some(title) = line.strip_prefix("## ") {
            out.push(Section { title: title.trim().into(), icon: None, text: String::new() });
        } else if let Some(section) = out.last_mut() {
            let icon = line.trim().strip_prefix("<!-- icon:").and_then(|l| l.strip_suffix("-->"));
            section.icon = section.icon.take().or(icon.map(|i| i.trim().into()));
            section.text.push_str(line);
            section.text.push('\n');
        }
    }
    out
}

/// Returns the HTML that becomes the PDF.
pub fn document(root: &Path, language: &str, style: Option<Style>) -> Result<String> {
    super::map::check(root)?;
    let lang = column(language);
    let say = |text| label(text, lang);
    let read = |file: &str| std::fs::read_to_string(root.join(file)).unwrap_or_default().replace("\r\n", "\n");
    let all = |endings: &[&str]| -> Vec<String> {
        facts::files(root, endings).iter().filter_map(|f| std::fs::read_to_string(f).ok()).collect()
    };

    let log = facts::changelog(&read("CHANGELOG.md"));
    let (Some(last), Some(first)) = (log.first(), log.last()) else {
        bail!("CHANGELOG.md has no version such as `## 1.0.0 - 2026-12-30`. The dates of the document come from there");
    };
    let compose = ["deploy/compose.yml", "compose.yml", "docker-compose.yml"].map(read).concat();
    let services = facts::services(&compose);
    let tables: Vec<_> = all(&[".sql"]).iter().flat_map(|t| facts::tables(t)).collect();
    let tests: Vec<_> = all(&[".test.ts", ".test.js", ".spec.ts"]).iter().flat_map(|t| facts::tests(t)).collect();
    let code = facts::files(&root.join("src"), &[".ts", ".js"]);
    let routes: Vec<_> =
        code.iter().filter_map(|f| std::fs::read_to_string(f).ok()).flat_map(|t| facts::routes(&t)).collect();
    let settings = facts::settings(&read(".env.example"));
    let brand = ["brand/brand.json", "../brand/brand.json"].iter().find_map(|p| Brand::load(&root.join(p)).ok());

    let mut book = Book::default();
    let (mut title, mut record) = (String::new(), String::new());
    for (part, icon) in PARTS {
        let text = read(part);
        if text.is_empty() {
            continue;
        }
        if let Some(secret) = secret(&text) {
            bail!("{part} seems to contain a secret (`{secret}…`). Take it out: this document will be shared");
        }
        let (head, rest) = text.trim_start().split_once('\n').context("a chapter needs a title and text")?;
        let name = escape(head.trim_start_matches("# ").trim());
        let (kept, builds): (Vec<&str>, Vec<&str>) = rest.lines().partition(|l| !l.starts_with("Build record: `"));
        let text = kept.join("\n");
        if part != "PROJECT.md" {
            book.part(icon, &name);
            book.write(&text, lang, |_, _| {});
            continue;
        }
        title = name;
        record = escape(builds.first().map_or("", |l| l.trim_start_matches("Build record: ").trim_matches('`')));
        let libraries = text.lines().skip_while(|l| *l != "## Stack").skip(1).take_while(|l| !l.starts_with("## "));
        let libraries = libraries.filter(|l| l.starts_with("| `")).count();
        book.part(icon, say("The project"));
        book.write(&text, lang, |book, section| match section {
            "What this is" => {
                let numbers = [
                    ("server", services.len(), "containers"),
                    ("database", tables.len(), "tables"),
                    ("test", tests.len(), "automatic checks"),
                    ("stack", libraries, "libraries"),
                ];
                book.body.push_str("<dl class=\"numbers\">");
                for (icon, n, name) in numbers.into_iter().filter(|(_, n, _)| *n > 0) {
                    let _ = write!(book.body, "<div>{}<dd>{n}</dd><dt>{}</dt></div>", icons::icon(icon), say(name));
                }
                book.body.push_str("</dl>");
            }
            "Structure" => {
                if !services.is_empty() {
                    book.section("server", say("Servers"));
                    book.body.push_str(&network(&services, lang));
                }
                if !tables.is_empty() {
                    book.section("database", say("Database"));
                    book.body.push_str(&schema(&tables, lang));
                }
                if !routes.is_empty() {
                    book.section("route", say("Routes of the API"));
                    book.body.push_str("<table class=\"routes\"><tbody>");
                    for r in &routes {
                        let (m, path, note) = (&r.method, escape(&r.path), inline(&r.note));
                        let _ = write!(
                            book.body,
                            "<tr><td><b class=\"{m}\">{m}</b></td><td><code>{path}</code></td><td>{note}</td></tr>"
                        );
                    }
                    book.body.push_str("</tbody></table>");
                }
                if !settings.is_empty() {
                    book.section("key", say("Settings and secrets"));
                    let note = "The values are not in this document. They are kept in the .env file of the server.";
                    let _ = write!(book.body, "<p>{}</p><ul class=\"keys\">", say(note));
                    for (name, note) in &settings {
                        let _ =
                            write!(book.body, "<li><code>{}</code><span>{}</span></li>", escape(name), escape(note));
                    }
                    book.body.push_str("</ul>");
                }
            }
            "Design system" => {
                if let Some(brand) = &brand {
                    book.body.push_str(&palette(brand));
                }
            }
            _ => {}
        });
    }
    if !tests.is_empty() {
        book.part("test", say("Automatic checks"));
        book.body.push_str("<ul class=\"checks\">");
        for test in &tests {
            let _ = write!(book.body, "<li>{}<span>{}</span></li>", icons::icon("check"), escape(test));
        }
        book.body.push_str("</ul>");
    }
    book.part("history", say("History of changes"));
    book.body.push_str("<ol class=\"log\">");
    for entry in &log {
        let _ = write!(book.body, "<li><b>{}</b><time>{}</time><ul>", escape(&entry.version), date(&entry.date, lang));
        for change in &entry.changes {
            let _ = write!(book.body, "<li>{}</li>", inline(change));
        }
        book.body.push_str("</ul></li>");
    }
    book.body.push_str("</ol></section>");
    book.contents.push_str("</ol></li>");

    let agency = brand.as_ref().map_or("NowRage", |b| b.agency.name.as_str());
    let (colours, logo) = brand.as_ref().and_then(cover).unwrap_or_default();
    let style = style.or(brand.as_ref().and_then(|b| b.document)).unwrap_or_else(|| Style::of(&title));
    let fonts = brand.as_ref().map(fonts).unwrap_or_default();
    // The margins of a page do not see the variables of the document.
    let (main, on) =
        brand.as_ref().and_then(pair).map_or(("#15171a".into(), "#f3f3f0".into()), |(a, b)| (a.hex(), b.hex()));
    let look = style.css().replace("$main", &main).replace("$on", &on);
    let mut card = String::new();
    for (icon, name, value) in [
        ("calendar", "Created", date(&first.date, lang)),
        ("tasks", "Last edited", date(&last.date, lang)),
        ("history", "Version", escape(&last.version)),
        ("person", "Prepared by", escape(agency)),
    ] {
        let _ = write!(card, "<div>{}<dt>{}</dt><dd>{value}</dd></div>", icons::icon(icon), say(name));
    }
    let mark =
        STANDARD.encode(MARK.replace("<svg ", "<svg width=\"15\" height=\"13.4\" ").replace("currentColor", "#15171a"));
    let quote = |t: &str| t.replace(['"', '\\', '<'], "");
    let running = format!(
        "@page{{@bottom-left{{content:url(data:image/svg+xml;base64,{mark}) \"  NowRage   nowrage.net\"}}\
         @bottom-center{{content:\"{}, {}\"}}}}",
        quote(&title),
        quote(&last.version)
    );
    Ok(format!(
        "<!doctype html><html lang=\"{}\"><head><meta charset=\"utf-8\">{POLICY}<title>{title}: {document}</title>\
         <style>{STYLE}{}{running}{colours}{fonts}</style></head><body>\
         <header><p>{document}</p><div>{logo}<p class=\"name\">{title}</p></div><dl>{card}</dl></header>\
         <nav><ol>{}</ol></nav>{}\
         <footer>{MARK}<div><p class=\"who\">NowRage</p><p>{}</p><p>{}</p>\
         <p><a href=\"https://nowrage.net\">nowrage.net</a><a href=\"mailto:contact@soyrage.es\">contact@soyrage.es</a></p></div>\
         <p class=\"record\">{}<code>{record}</code></p></footer></body></html>",
        LANGUAGES[lang],
        look,
        book.contents,
        book.body,
        say("Made with shiprage, a free tool by NowRage"),
        say("Websites, online shops, bookings and custom software. We can also review a project like this one."),
        say("Build record"),
        document = say("Technical document"),
    ))
}

/// The way of a visit, from the visitor to the data.
fn network(services: &[facts::Service], lang: usize) -> String {
    let mut out = format!(
        "<div class=\"net\"><div class=\"row\"><div class=\"box who\">{}<b>{}</b></div></div>",
        icons::icon("person"),
        label("Visitor", lang)
    );
    for row in facts::rows(services.to_vec()) {
        out.push_str("<div class=\"row\">");
        for s in row {
            let image = if s.image.is_empty() { label("built by this project", lang).into() } else { escape(&s.image) };
            let (class, state) =
                if s.open { ("box open", "Reached from the internet") } else { ("box", "Closed to the internet") };
            let _ = write!(
                out,
                "<div class=\"{class}\">{}<b>{}</b><span>{image}</span><em>{}</em></div>",
                icons::icon(icons::container(&s.image, &s.name)),
                escape(&s.name),
                label(state, lang)
            );
        }
        out.push_str("</div>");
    }
    out + "</div>"
}

fn schema(tables: &[facts::Table], lang: usize) -> String {
    let mut out = String::from("<div class=\"schema\">");
    if tables.iter().any(|t| t.columns.iter().any(|c| c.personal)) {
        let _ = write!(out, "<p class=\"legend\">{}{}</p>", icons::icon("person"), label("personal data", lang));
    }
    out.push_str("<div class=\"tables\">");
    for table in tables {
        let _ = write!(out, "<div><h3>{}</h3>", escape(&table.name));
        for c in &table.columns {
            let icon = match c {
                _ if c.key => icons::icon("key"),
                _ if !c.to.is_empty() => icons::icon("link"),
                _ if c.personal => icons::icon("person"),
                _ => String::new(),
            };
            let class = if c.personal { " class=\"personal\"" } else { "" };
            let _ = write!(out, "<p{class}>{icon}<span>{}</span><i>{}</i></p>", escape(&c.name), escape(&c.kind));
        }
        out.push_str("</div>");
    }
    out + "</div></div>"
}

fn palette(brand: &Brand) -> String {
    let mut out = String::from("<div class=\"palette\">");
    for c in &brand.colors {
        let Ok(hex) = Rgb::parse(&c.hex) else { continue };
        let _ = write!(
            out,
            "<div><i style=\"background:{hex}\"></i><b>{}</b><code>{hex}</code><span>{}</span></div>",
            escape(&c.name),
            escape(&c.role),
            hex = hex.hex()
        );
    }
    out + "</div>"
}

/// The client's colour and the one that is read on it.
fn pair(brand: &Brand) -> Option<(Rgb, Rgb)> {
    let background = Rgb::parse(&brand.colors.first()?.hex).ok()?;
    let (light, dark) = (Rgb::parse("#ffffff").ok()?, Rgb::parse("#15171a").ok()?);
    // The reversed logo is drawn for coloured backgrounds, and the words follow it.
    let on_dark = background.contrast(light) >= if brand.logo.reversed.is_some() { 3.0 } else { 4.5 };
    Some((background, if on_dark { light } else { dark }))
}

/// Colour and logo of the client.
fn cover(brand: &Brand) -> Option<(String, String)> {
    let (background, ink) = pair(brand)?;
    let on_dark = ink == Rgb::parse("#ffffff").ok()?;
    let logo = if on_dark { brand.logo.reversed.as_ref() } else { None };
    let logo = logo
        .and_then(|p| std::fs::read(p).ok())
        .map(|svg| format!("<img alt=\"\" src=\"data:image/svg+xml;base64,{}\">", STANDARD.encode(svg)));
    Some((format!(":root{{--main:{};--on:{}}}", background.hex(), ink.hex()), logo.unwrap_or_default()))
}

fn inline(text: &str) -> String {
    let events = Parser::new(text).filter(|e| !matches!(e, Event::Html(_) | Event::InlineHtml(_)));
    let mut out = String::new();
    pulldown_cmark::html::push_html(&mut out, events);
    out.trim().trim_start_matches("<p>").trim_end_matches("</p>").into()
}

/// The text of a section. Table heads of the engine are translated, and a table whose last column says
/// what is checked and what is pending gets a sign on each row and a count above.
fn html(text: &str, section: &str, lang: usize) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    let mut head = false;
    let events = Parser::new_ext(text, options).filter_map(|event| {
        match &event {
            // Comments and raw HTML belong to the source, not to the document.
            Event::Html(_) | Event::InlineHtml(_) => return None,
            Event::Start(Tag::TableHead) => head = true,
            Event::End(TagEnd::TableHead) => head = false,
            Event::Text(t) if head => return Some(Event::Text(label(t, lang).to_string().into())),
            _ => {}
        }
        Some(event)
    });
    let mut out = String::new();
    pulldown_cmark::html::push_html(&mut out, events);
    let icon = match section {
        "Stack" => "stack",
        "Commands" => "terminal",
        "Structure" => "folder",
        _ => return signs(&out, lang),
    };
    out.replace("<tr><td>", &format!("<tr><td>{}", icons::icon(icon)))
}

fn signs(page: &str, lang: usize) -> String {
    let waits = |row: &str| {
        let cell = row.rsplit("<td>").next().unwrap_or("").to_lowercase();
        PENDING.iter().any(|p| cell.starts_with(p))
    };
    let rows: Vec<&str> = page.split_inclusive("</tr>").collect();
    let (total, open) = (rows.iter().filter(|r| r.contains("<td>")).count(), rows.iter().filter(|r| waits(r)).count());
    if open == 0 {
        return page.into();
    }
    let done = total - open;
    let mut out = format!(
        "<div class=\"state\"><p>{}<b>{done}</b> {}</p><p>{}<b>{open}</b> {}</p><i style=\"width:{}%\"></i></div>",
        icons::icon("check"),
        label("checked", lang),
        icons::icon("open"),
        label("pending", lang),
        done * 100 / total
    );
    for row in rows {
        match row.rfind("<td>") {
            Some(at) => {
                let (class, icon) = if waits(row) { ("waits", "open") } else { ("done", "check") };
                let _ = write!(out, "{}<td class=\"{class}\">{}{}", &row[..at], icons::icon(icon), &row[at + 4..]);
            }
            None => out.push_str(row),
        }
    }
    out
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// The beginning of anything that looks like a key or a password with a value.
fn secret(text: &str) -> Option<String> {
    const KEYS: [&str; 6] = ["sk_live_", "sk-ant-", "ghp_", "AKIA", "-----BEGIN", "xoxb-"];
    if let Some(key) = KEYS.iter().find(|k| text.contains(**k)) {
        return Some((*key).to_string());
    }
    text.split_whitespace().find_map(|word| {
        // postgres://user:password@host
        let (_, rest) = word.split_once("://")?;
        let (user, _) = rest.split_once('@')?;
        let (_, password) = user.split_once(':')?;
        let real = password.len() > 5 && !password.contains(['$', '{', '<', '*']) && password != "password";
        real.then(|| word.chars().take(12).collect())
    })
}

pub fn pdf(root: &Path, lang: &str, style: Option<Style>) -> Result<Vec<u8>> {
    let page = std::env::temp_dir().join(format!("shiprage-dossier-{}.html", std::process::id()));
    std::fs::write(&page, document(root, lang, style)?)?;
    let pdf = crate::pack::print::html_to_pdf(&page, false);
    let _ = std::fs::remove_file(&page);
    pdf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_are_listed_and_only_the_words_of_the_engine_are_translated() {
        let mut book = Book::default();
        book.part("about", "x");
        let text = "<!-- shiprage:map -->\n## Stack\n\n| Library | Stack |\n|---|---|\n| Folder | y |\n\n## Copias\n<!-- icon: backup -->\n\nCada día.\n";
        book.write(text, 1, |_, _| {});
        assert!(book.contents.contains("<i>1.1</i>Tecnología") && book.contents.contains("<i>1.2</i>Copias"));
        assert!(book.body.contains("<th>Librería</th>") && book.body.contains("Folder</td>"));
        assert!(book.body.contains(&icons::icon("backup")) && !book.body.contains("shiprage:map"));
    }

    #[test]
    fn each_client_has_a_look_and_keeps_it() {
        assert_eq!(Style::of("Onda"), Style::of("Onda"));
        let looks: Vec<_> = ["Onda", "grapa", "nácar", "Lola", "Norte", "Umbría"].map(Style::of).to_vec();
        assert!(looks.iter().any(|s| *s != looks[0]), "{looks:?}");
    }

    #[test]
    fn pending_measures_are_counted_and_marked() {
        let page = html(
            "| Riesgo | Comprobado |\n|---|---|\n| a | Prueba |\n| b | Pendiente: en el servidor |\n",
            "Medidas",
            1,
        );
        assert!(page.contains("<b>1</b> comprobadas") && page.contains("<b>1</b> pendientes"));
        assert!(page.contains("class=\"done\"") && page.contains("class=\"waits\""));
    }

    #[test]
    fn dates_are_written_as_people_do() {
        assert_eq!(date("2026-12-30", 0), "30 December 2026");
        assert_eq!(date("2026-03-01", 1), "1 de marzo de 2026");
        assert_eq!(date("soon", 3), "soon");
        assert!(MONTHS.iter().all(|m| m.split(' ').count() == 12));
    }

    #[test]
    fn html_from_the_project_does_not_reach_the_page() {
        for text in
            ["a <script>fetch('file:///x')</script> b", "<img src=x onerror=alert(1)>\n", "<iframe src=\"file:///\">"]
        {
            let page = inline(text) + &html(text, "", 0);
            assert!(!page.contains("<script") && !page.contains("<img") && !page.contains("<iframe"), "{page}");
        }
    }

    #[test]
    fn a_shared_document_cannot_carry_a_password() {
        assert!(secret("DATABASE_URL=postgres://api:hunter2000@db/x").is_some());
        assert!(secret("postgres://booking_api:${API_PASSWORD}@db:5432/booking and https://nowrage.net").is_none());
        assert!(secret("mailto a@b.es, the password is in .env").is_none());
    }
}
