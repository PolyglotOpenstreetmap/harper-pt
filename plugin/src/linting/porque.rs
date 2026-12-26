//! `PortuguesePorque`: *porque*, *por que*, *por quê* and *porquê*, where only one is right.
//!
//! - the noun: *o porque de* → *o porquê de*;
//! - at the end of a question: *Saiu por que?* → *por quê* in Brazil, *porquê* in Portugal;
//! - at the start of a question, in Brazil only: *Porque você saiu?* → *Por que*. Portugal
//!   writes *porque* there.

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run};
use crate::spell::Dialect;

pub fn check(context: Context, run: &Run) -> Vec<Lint> {
    let last = run.words.len();
    let brazil = context.dialect == Dialect::Brazilian;
    (0..last)
        .filter_map(|at| {
            let count = if run.text(at) == "porque" {
                1
            } else if run.reads(at, "por que") {
                2
            } else {
                return None;
            };
            let asked = run.after == Some('?');
            let (right, why) = if run.text_before(at) == "o"
                && matches!(run.text(at + count), "de" | "da" | "do" | "das" | "dos")
            {
                (
                    "porquê",
                    ("O substantivo é ‘porquê’", "As a noun it is “porquê”"),
                )
            } else if asked && at + count == last {
                (
                    if brazil { "por quê" } else { "porquê" },
                    (
                        "No fim da pergunta leva acento",
                        "At the end of a question it has an accent",
                    ),
                )
            } else if asked
                && brazil
                && count == 1
                && at == 0
                && matches!(run.before, None | Some('.' | '!' | '?'))
            {
                (
                    "por que",
                    (
                        "Na pergunta escreve-se separado",
                        "In a question it is written as two words",
                    ),
                )
            } else {
                return None;
            };
            let why = context.say(why, right);
            Some(run.fix(at, count, right, LintKind::Grammar, why))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_clean_in, assert_fix, assert_fix_in};
    use crate::spell::Dialect::European;

    const RULE: &str = "PortuguesePorque";

    #[test]
    fn in_brazil() {
        for (wrong, right) in [
            ("Porque você saiu?", "Por que você saiu?"),
            ("Você saiu por que?", "Você saiu por quê?"),
            ("Não sei o porque da demora.", "Não sei o porquê da demora."),
        ] {
            assert_fix(RULE, wrong, right);
        }
        for text in [
            "Saí porque quis. Por que você saiu?",
            "Saiu, por quê? Porque quis.",
            "O motivo por que saí é esse.",
        ] {
            assert_clean(RULE, text);
        }
    }

    #[test]
    fn in_portugal() {
        assert_fix_in(European, RULE, "Saíste porque?", "Saíste porquê?");
        assert_clean_in(European, RULE, "Porque saíste? Porquê?");
    }
}
