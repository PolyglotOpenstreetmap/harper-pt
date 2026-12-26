//! `PortugueseCrase`: *à* where no article can hide in it.
//!
//! *À* is the preposition *a* and the article *a* in one, so it stands before feminine nouns
//! only. Whether a feminine noun takes the article often depends on the meaning, so *à* that is
//! missing is left alone, and only *à* that is certainly wrong is reported:
//!
//! - before an infinitive: *à partir de*, *à fazer*;
//! - before pronouns that take no article: *à ele*, *à você*, *à essa*;
//! - in set phrases with a masculine noun: *à pé*, *à prazo*;
//! - between a word and itself: *cara à cara*.

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run};
use crate::spell::is_infinitive;

const PRONOUNS: &[&str] = &[
    "ele", "ela", "eles", "elas", "mim", "ti", "si", "você", "vocês", "nós", "vós", "isso", "isto",
    "esse", "esses", "essa", "essas", "este", "estes", "esta", "estas", "ninguém", "alguém",
    "cada", "qualquer", "quem", "cujo", "cuja", "cujos", "cujas",
];

const MASCULINE: &[&str] = &["pé", "prazo", "bordo", "cavalo", "lápis"];

const REPEATED: &[&str] = &["passo", "frente", "cara", "gota", "dia", "face", "ponta"];

pub fn check(context: Context, run: &Run) -> Vec<Lint> {
    (0..run.words.len())
        .filter(|&at| matches!(run.text(at), "à" | "às"))
        .filter_map(|at| {
            let next = run.words.get(at + 1).filter(|w| !w.is_capitalized())?;
            let word = next.text.as_str();
            let why = if is_infinitive(word) {
                (
                    "Antes de verbo no infinitivo não há crase",
                    "Before an infinitive there is no article, so no accent",
                )
            } else if PRONOUNS.contains(&word) {
                (
                    "Antes deste pronome não há crase",
                    "This pronoun takes no article, so no accent",
                )
            } else if MASCULINE.contains(&word) {
                (
                    "Antes de palavra masculina não há crase",
                    "Before a masculine word there is no accent",
                )
            } else if REPEATED.contains(&word) && run.text_before(at) == word {
                (
                    "Entre palavras repetidas não há crase",
                    "Between repeated words there is no accent",
                )
            } else {
                return None;
            };
            let fixed = format!("a {}", next.written);
            Some(run.fix(at, 2, &fixed, LintKind::Grammar, context.say(why, &fixed)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    const RULE: &str = "PortugueseCrase";

    #[test]
    fn wrong() {
        for (wrong, right) in [
            (
                "À partir de hoje fecha às seis.",
                "A partir de hoje fecha às seis.",
            ),
            ("Começou à chover.", "Começou a chover."),
            ("Entreguei à ele.", "Entreguei a ele."),
            ("Peço à vocês que venham.", "Peço a vocês que venham."),
            ("Vou à pé.", "Vou a pé."),
            ("Ficaram cara à cara.", "Ficaram cara a cara."),
        ] {
            assert_fix(RULE, wrong, right);
        }
    }

    #[test]
    fn right() {
        for text in [
            "Vou à praia às duas da tarde.",
            "Um prato servido à colher.",
            "Dei à mulher à minha frente.",
            "À medida que o tempo passa, sinto-me à vontade.",
            "Referia-se à Ela, a revista.",
        ] {
            assert_clean(RULE, text);
        }
    }
}
