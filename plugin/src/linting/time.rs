//! Stretches of time.
//!
//! - `PortugueseTimeAgo`: *a dois anos atrás* for *há dois anos*;
//! - `PortugueseRedundantAgo`: *há dois anos atrás*, which says it twice;
//! - `PortugueseTimeElapsed`: *fazem dois anos que*: *fazer* has no subject here, so it stays
//!   in the singular.

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run, is_number, is_time_unit};

/// How many words from `at` on are an amount of time (*dois anos*, *muito tempo*)? Zero if they
/// are none.
fn amount(run: &Run, at: usize) -> usize {
    let vague = [
        "muito", "muitos", "muitas", "alguns", "algumas", "poucos", "poucas", "vários", "várias",
        "um", "uma", "uns", "umas",
    ];
    let counted = run
        .words
        .get(at)
        .is_some_and(|w| is_number(w) || vague.contains(&w.text.as_str()));
    let unit = run.text(at + 1);
    if counted && (is_time_unit(unit) || unit == "tempo") {
        2
    } else {
        0
    }
}

/// The words from `at` on are an amount of time and *atrás*, and this is not *atrás de*, the place.
fn ago(run: &Run, at: usize) -> Option<(usize, String)> {
    let count = amount(run, at);
    let place = [
        "de", "do", "da", "dos", "das", "dele", "dela", "deles", "delas",
    ];
    (count > 0 && run.text(at + count) == "atrás" && !place.contains(&run.text(at + count + 1)))
        .then(|| {
            let written: Vec<&str> = run.words[at..at + count]
                .iter()
                .map(|w| w.written.as_str())
                .collect();
            (count, format!("há {}", written.join(" ")))
        })
}

pub fn check_ago(context: Context, run: &Run) -> Vec<Lint> {
    (0..run.words.len())
        .filter(|&at| matches!(run.text(at), "a" | "à"))
        // `de 10 a 15 anos atrás`.
        .filter(|&at| at == 0 || !is_number(&run.words[at - 1]))
        .filter_map(|at| {
            let (count, fixed) = ago(run, at + 1)?;
            let why = context.say(
                (
                    "Tempo passado escreve-se com ‘há’",
                    "Time that has passed is written with “há”",
                ),
                &fixed,
            );
            Some(run.fix(at, count + 2, &fixed, LintKind::Grammar, why))
        })
        .collect()
}

pub fn check_redundant(context: Context, run: &Run) -> Vec<Lint> {
    (0..run.words.len())
        .filter(|&at| run.text(at) == "há")
        .filter_map(|at| {
            let (count, fixed) = ago(run, at + 1)?;
            let why = context.say(
                (
                    "‘Há’ já indica tempo passado; ‘atrás’ sobra",
                    "“Há” already means that the time has passed, so “atrás” is not needed",
                ),
                &fixed,
            );
            Some(run.fix(at, count + 2, &fixed, LintKind::Redundancy, why))
        })
        .collect()
}

pub fn check_elapsed(context: Context, run: &Run) -> Vec<Lint> {
    let at = usize::from(matches!(run.text(0), "já" | "hoje"));
    let singular = match run.text(at) {
        "fazem" => "faz",
        "faziam" => "fazia",
        _ => return Vec::new(),
    };
    let count = amount(run, at + 1);
    // `Fazem dois anos de curso` may have people for a subject.
    let elapsed = matches!(
        run.text(at + 1 + count),
        "que" | "desde" | "hoje" | "amanhã"
    );
    if !run.opens(0) || count == 0 || run.text(at + 2) == "tempo" || !elapsed {
        return Vec::new();
    }
    let why = context.say(
        (
            "Com tempo decorrido, ‘fazer’ fica no singular",
            "For time that has passed, “fazer” stays in the singular",
        ),
        singular,
    );
    vec![run.fix(at, 1, singular, LintKind::Agreement, why)]
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn ago() {
        let rule = "PortugueseTimeAgo";
        assert_fix(
            rule,
            "Mudou-se a dois anos atrás.",
            "Mudou-se há dois anos.",
        );
        assert_fix(rule, "A 10 minutos atrás chovia.", "Há 10 minutos chovia.");
        for text in [
            "Aconteceu de 10 a 15 anos atrás.",
            "Fica a dois dias de viagem.",
            "Voltou dois anos atrás.",
        ] {
            assert_clean(rule, text);
        }
    }

    #[test]
    fn redundant_ago() {
        let rule = "PortugueseRedundantAgo";
        assert_fix(
            rule,
            "Há muito tempo atrás vivi ali.",
            "Há muito tempo vivi ali.",
        );
        assert_fix(rule, "Saiu há três dias atrás.", "Saiu há três dias.");
        assert_clean(rule, "Está há três dias atrás das grades.");
        assert_clean(rule, "Saiu há três dias.");
    }

    #[test]
    fn elapsed() {
        let rule = "PortugueseTimeElapsed";
        assert_fix(
            rule,
            "Fazem dois anos que não o vejo.",
            "Faz dois anos que não o vejo.",
        );
        assert_fix(
            rule,
            "Já fazem 20 dias que choveu.",
            "Já faz 20 dias que choveu.",
        );
        for text in [
            "Fazem dois anos de curso e saem.",
            "Eles fazem dois anos amanhã.",
            "Faz dois anos que não o vejo.",
            "Fazem dois bolos que todos comem.",
        ] {
            assert_clean(rule, text);
        }
    }
}
