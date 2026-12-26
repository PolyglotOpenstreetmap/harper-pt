//! `PortugueseMonth`: months are written small in dates (*12 de março de 2004*): in Brazil since
//! long, in Portugal since the spelling agreement of 1990. Only full dates are checked, because
//! streets and holidays keep their capital (*Rua 25 de Março*, *7 de Setembro*).

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run};

const MONTHS: &[&str] = &[
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

pub fn check(context: Context, run: &Run) -> Vec<Lint> {
    (2..run.words.len())
        .filter(|&at| {
            let month = &run.words[at];
            let year = run.words.get(at + 2);
            MONTHS.contains(&month.text.as_str())
                && month.is_capitalized()
                && month.written.chars().skip(1).all(|c| !c.is_uppercase())
                && run.text(at - 1) == "de"
                && run.words[at - 2].is_digits()
                && run.text(at + 1) == "de"
                && year.is_some_and(|y| y.is_digits() && y.text.len() == 4)
        })
        .map(|at| {
            let month = &run.words[at];
            let why = context.say(
                (
                    "Os meses escrevem-se com minúscula",
                    "Months are written with a small letter",
                ),
                &month.text,
            );
            super::common::lint(
                month.span,
                LintKind::Capitalization,
                why,
                vec![super::common::replace(&month.text)],
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn months() {
        let rule = "PortugueseMonth";
        assert_fix(rule, "Em 12 de Março de 2004.", "Em 12 de março de 2004.");
        for text in [
            "Em 12 de março de 2004.",
            "Na Rua 25 de Março, no Rio de Janeiro.",
            "O feriado de 7 de Setembro.",
        ] {
            assert_clean(rule, text);
        }
    }
}
