//! The questions no project starts without, asked in the terminal and saved where the
//! `client-interview` skill continues from.

use std::fmt::Write as _;

pub struct Question {
    pub en: &'static str,
    pub es: &'static str,
    /// Shown under the question: what a useful answer looks like.
    pub hint_en: &'static str,
    pub hint_es: &'static str,
}

const fn q(en: &'static str, es: &'static str, hint_en: &'static str, hint_es: &'static str) -> Question {
    Question { en, es, hint_en, hint_es }
}

pub const QUESTIONS: [Question; 10] = [
    q(
        "What is the business? Describe it so a stranger could picture it.",
        "¿Qué negocio es? Descríbelo para que un desconocido lo imagine.",
        "Not \"a clothes shop\": secondhand workwear for men, in Ruzafa and online, 30 to 90 €.",
        "No \"una tienda de ropa\": ropa de trabajo de segunda mano, en Ruzafa y online, de 30 a 90 €.",
    ),
    q(
        "Does it sell products, services or both? Which, and which one sells best?",
        "¿Vende productos, servicios o ambos? ¿Cuáles, y cuál se vende más?",
        "Names and prices. Mark the best seller.",
        "Nombres y precios. Marca el más vendido.",
    ),
    q(
        "Is there a catalogue already? Where, how many items, with which photos?",
        "¿Tiene ya productos o catálogo? ¿Dónde, cuántos y con qué fotos?",
        "Shopify, a spreadsheet, Instagram, paper, or nothing yet.",
        "Shopify, una hoja de cálculo, Instagram, papel o nada todavía.",
    ),
    q(
        "Who is it for? Describe one real buyer.",
        "¿A quién va dirigido? Describe a un comprador real.",
        "Age, situation, taste, budget, and where they look today.",
        "Edad, situación, gustos, presupuesto y dónde busca hoy.",
    ),
    q(
        "What should a visitor do? One action.",
        "¿Qué debe hacer quien visite la web? Una sola acción.",
        "Book, buy, call, ask for a quote, visit. How many happen in a month today?",
        "Reservar, comprar, llamar, pedir presupuesto, visitar. ¿Cuántas hay hoy al mes?",
    ),
    q(
        "Why this business and not the one next door?",
        "¿Por qué este negocio y no el de al lado?",
        "What clients thank them for, in their words.",
        "Lo que los clientes le agradecen, con sus palabras.",
    ),
    q(
        "References: two or three sites they like, with links, and one they dislike.",
        "Referencias: dos o tres webs que le gusten, con enlace, y una que no.",
        "And what exactly they like in each.",
        "Y qué le gusta exactamente de cada una.",
    ),
    q(
        "What proof exists? Photos, reviews, cases, licences.",
        "¿Qué pruebas hay? Fotos, reseñas, trabajos, licencias.",
        "Only what is real and can be sent.",
        "Solo lo que es real y se puede enviar.",
    ),
    q(
        "Who opens the proposal, who decides, and what worries them?",
        "¿Quién abre la propuesta, quién decide y qué le preocupa?",
        "The owner on a phone, a marketing director in a meeting...",
        "El dueño en el móvil, una directora de marketing en una reunión...",
    ),
    q(
        "Date, budget range and anything that cannot be missing.",
        "Fecha, rango de presupuesto y lo que no puede faltar.",
        "Also who will update the site later.",
        "También quién actualizará la web después.",
    ),
];

/// `docs/interview.md`. Unanswered questions become questions for the client, never guesses.
pub fn document(name: &str, answers: &[String], spanish: bool) -> String {
    let mut o = format!(
        "# {name}: interview\n\nAnswered by: agency, in the terminal · Updated: {}\n\n## Answers\n",
        crate::today()
    );
    let mut open = String::new();
    for (question, answer) in QUESTIONS.iter().zip(answers.iter().map(|a| a.trim()).chain(std::iter::repeat(""))) {
        let text = if spanish { question.es } else { question.en };
        if answer.is_empty() {
            let _ = writeln!(open, "- [ ] {text}");
        } else {
            let _ = write!(o, "\n**{text}**\n\n{answer}\n");
        }
    }
    if !open.is_empty() {
        let _ = write!(o, "\n## Ask the client\n\n{open}");
    }
    o + "\n## Next\n\nContinue with the `client-interview` skill: push on vague answers, settle the open ones and write the decisions table.\n"
}

/// How many questions are still open, or `None` when nobody has started.
pub fn open_questions(document: Option<&str>) -> Option<usize> {
    document.map(|d| d.lines().filter(|l| l.trim_start().starts_with("- [ ]")).count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_becomes_a_question_not_an_answer() {
        let text = document("Lola", &["Peluquería de barrio".into(), " ".into()], true);
        assert!(text.contains("Peluquería de barrio"));
        assert_eq!(open_questions(Some(&text)), Some(QUESTIONS.len() - 1));
        assert_eq!(open_questions(None), None);
    }
}
