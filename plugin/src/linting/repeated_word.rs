//! `PortugueseRepeatedWord`: a small word typed twice (`de de`). Only words that never follow
//! themselves in a correct sentence; *se se*, *nos nos*, *que que* and *para para* do.

use harper_core::Span;
use harper_core::linting::{Lint, LintKind, Suggestion};

use super::common::{Context, Run, lint};
use crate::messages::MessageLanguage;

const WORDS: &[&str] = &[
    "de", "da", "do", "das", "dos", "e", "o", "os", "as", "um", "uma", "em", "no", "na", "ao",
    "com", "por", "pelo", "pela", "mas", "ou",
];

pub fn check(context: Context, run: &Run) -> Vec<Lint> {
    (1..run.words.len())
        .filter(|&at| {
            let (first, second) = (&run.words[at - 1], &run.words[at]);
            // `do Do contra`: the second one starts a name.
            WORDS.contains(&first.text.as_str()) && second.written == first.text
        })
        // `nome e e-mail`.
        .filter(|&at| at + 1 < run.words.len() || run.after != Some('-'))
        .map(|at| {
            let word = run.text(at);
            let why = match context.language {
                MessageLanguage::Portuguese => format!("‘{word}’ está repetido."),
                MessageLanguage::English => format!("“{word}” is written twice."),
            };
            let span = Span::new(run.words[at - 1].span.end, run.words[at].span.end);
            lint(span, LintKind::Repetition, why, vec![Suggestion::Remove])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn repeated_words() {
        let rule = "PortugueseRepeatedWord";
        assert_fix(rule, "Saiu de de casa.", "Saiu de casa.");
        assert_fix(rule, "O o carro parou.", "O carro parou.");
        for text in [
            "Ele não sabe se se pode.",
            "O que que foi?",
            "Isto nos nos fez pensar.",
            "Vamos e, e também.",
            "Indique o nome e e-mail.",
        ] {
            assert_clean(rule, text);
        }
    }
}
