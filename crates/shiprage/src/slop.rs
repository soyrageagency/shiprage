//! Copy-level tells that make a site read as template or machine output.
//!
//! Deliberately narrow: each list holds phrases that almost never appear in copy a
//! person wrote for one specific business. Covers English, Spanish, Portuguese, French,
//! German and Italian. Matching is case-insensitive on visible text only.

use crate::html::PageFacts;
use crate::model::{Area, Findings, Status};

const GENERIC_CTAS: &[&str] = &[
    // en
    "get started",
    "learn more",
    "read more",
    "click here",
    "try now",
    "explore",
    "discover more",
    "find out more",
    "submit",
    "start now",
    "sign up now",
    "see more",
    // es
    "empezar",
    "comenzar",
    "saber más",
    "leer más",
    "más información",
    "haz clic aquí",
    "descubre más",
    "descubrir",
    "enviar",
    "ver más",
    // pt
    "saiba mais",
    "comece agora",
    "clique aqui",
    "descubra mais",
    // fr
    "en savoir plus",
    "commencer",
    "cliquez ici",
    "découvrir",
    "voir plus",
    // de
    "mehr erfahren",
    "jetzt starten",
    "hier klicken",
    "mehr lesen",
    "entdecken",
    // it
    "scopri di più",
    "inizia ora",
    "clicca qui",
    "leggi di più",
];

const BUZZWORDS: &[&str] = &[
    // en
    "seamless",
    "cutting-edge",
    "cutting edge",
    "revolutionary",
    "next-generation",
    "next-gen",
    "game-changer",
    "game changer",
    "unleash",
    "elevate your",
    "empower",
    "supercharge",
    "world-class",
    "best-in-class",
    "state-of-the-art",
    "synergy",
    "holistic",
    "next level",
    "unlock the power",
    "in today's fast-paced",
    // es
    "vanguardia",
    "revolucionari",
    "de última generación",
    "soluciones integrales",
    "siguiente nivel",
    "potencia tu",
    "sinergia",
    "disruptiv",
    "experiencia única",
    "a medida de tus necesidades",
    "líderes en el sector",
    "en el mundo actual",
    "transformación digital",
    // pt
    "de ponta",
    "revolucionári",
    "próximo nível",
    "soluções completas",
    // fr
    "de pointe",
    "révolutionnaire",
    "nouvelle génération",
    "niveau supérieur",
    "solutions sur mesure",
    // de
    "bahnbrechend",
    "revolutionär",
    "nächste level",
    "ganzheitlich",
    "maßgeschneiderte lösungen",
    // it
    "all'avanguardia",
    "rivoluzionari",
    "livello successivo",
    "soluzioni su misura",
];

const PLACEHOLDERS: &[&str] = &[
    "lorem ipsum",
    "dolor sit amet",
    "john doe",
    "jane doe",
    "acme inc",
    "acme corp",
    "your company name",
    "tu empresa aquí",
    "nombre de tu empresa",
    "[real data]",
    "[placeholder]",
    "todo:",
    "123-456-7890",
    "(555) ",
    "example@example.com",
    "info@example.com",
    "texto de ejemplo",
    "texte d'exemple",
    "beispieltext",
    "testo di esempio",
];

pub fn check(x: &PageFacts, f: &mut Findings) {
    use Area::Slop;
    let text = x.text.to_lowercase();
    let words = text.split_whitespace().count().max(1);

    let placeholders: Vec<&str> = PLACEHOLDERS.iter().copied().filter(|p| text.contains(p)).collect();
    f.check(
        Slop,
        "placeholders",
        placeholders.is_empty(),
        Status::Fail,
        "No placeholder text found.",
        format!("Placeholder text is live: {}.", quote_list(&placeholders)),
    );

    let generic: Vec<&str> = {
        let mut v: Vec<&str> = x
            .cta_texts
            .iter()
            .filter_map(|c| {
                let c = c.trim().trim_end_matches(['→', '›', '>', '.']).trim().to_lowercase();
                GENERIC_CTAS.iter().copied().find(|g| *g == c)
            })
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    f.check(
        Slop,
        "generic-cta",
        generic.is_empty(),
        Status::Warn,
        "Links and buttons say what happens next.",
        format!("Generic link or button labels: {}. Say what the visitor gets instead.", quote_list(&generic)),
    );

    let buzz: Vec<&str> = BUZZWORDS.iter().copied().filter(|b| text.contains(b)).collect();
    let st = match buzz.len() {
        0 => Status::Pass,
        1 => Status::Info,
        _ => Status::Warn,
    };
    f.push(
        Slop,
        "buzzwords",
        st,
        if buzz.is_empty() {
            "No stock marketing phrases found.".to_string()
        } else {
            format!("Stock phrases: {}. Replace with a concrete claim about this business.", quote_list(&buzz))
        },
    );

    // Long dashes in body copy are a strong tell of generated text when dense.
    let dashes = x.text.matches('—').count();
    let per_k = dashes as f64 * 1000.0 / words as f64;
    if words >= 150 {
        f.check(
            Slop,
            "em-dash-density",
            per_k <= 3.0,
            Status::Warn,
            format!("{dashes} em dashes in {words} words."),
            format!("{dashes} em dashes in {words} words ({per_k:.1} per 1,000). Dense dashes read as generated copy."),
        );
    }
}

fn quote_list(items: &[&str]) -> String {
    items.iter().take(6).map(|s| format!("\"{s}\"")).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Status;

    fn run(cta: &[&str], text: &str) -> Vec<(String, Status)> {
        let mut x = PageFacts::default();
        x.cta_texts = cta.iter().map(|s| s.to_string()).collect();
        x.text = text.to_string();
        let mut f = Findings::default();
        check(&x, &mut f);
        f.0.into_iter().map(|r| (r.id.to_string(), r.status)).collect()
    }

    fn status(r: &[(String, Status)], id: &str) -> Status {
        r.iter().find(|(i, _)| i == id).map(|(_, s)| *s).unwrap()
    }

    #[test]
    fn flags_generic_ctas_in_both_languages() {
        let r = run(&["Learn more →", "Reserva tu primera sesión", "Saber más"], "");
        assert_eq!(status(&r, "generic-cta"), Status::Warn);
        let r = run(&["Reserva tu primera sesión", "Ver precios de fisioterapia"], "");
        assert_eq!(status(&r, "generic-cta"), Status::Pass);
        let r = run(&["En savoir plus", "Mehr erfahren"], "");
        assert_eq!(status(&r, "generic-cta"), Status::Warn);
    }

    #[test]
    fn placeholders_fail() {
        let r = run(&[], "Lorem ipsum dolor sit amet");
        assert_eq!(status(&r, "placeholders"), Status::Fail);
    }

    #[test]
    fn buzzword_thresholds() {
        assert_eq!(status(&run(&[], "Plain words about knees."), "buzzwords"), Status::Pass);
        assert_eq!(status(&run(&[], "Una experiencia única."), "buzzwords"), Status::Info);
        assert_eq!(status(&run(&[], "Seamless and cutting-edge."), "buzzwords"), Status::Warn);
    }

    #[test]
    fn em_dash_needs_enough_text() {
        let short = "word — word — word";
        assert!(run(&[], short).iter().all(|(i, _)| i != "em-dash-density"));
        let long = format!("{} {}", "word ".repeat(200), "— ".repeat(5));
        assert_eq!(status(&run(&[], &long), "em-dash-density"), Status::Warn);
    }
}
