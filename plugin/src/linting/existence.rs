//! `PortugueseExistentialHaver`: *haver* in the sense of *existir* has no subject and stays in
//! the singular: *houve problemas*, *havia muitos*, *pode haver casos*.

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run, is_number, is_participle};

const AUXILIARIES: &[(&str, &str)] = &[
    ("vão", "vai"),
    ("iam", "ia"),
    ("podem", "pode"),
    ("podiam", "podia"),
    ("poderiam", "poderia"),
    ("poderão", "poderá"),
    ("devem", "deve"),
    ("deviam", "devia"),
    ("deveriam", "deveria"),
    ("deverão", "deverá"),
    ("costumam", "costuma"),
    ("costumavam", "costumava"),
];

const QUANTITIES: &[&str] = &[
    "muitos", "muitas", "vários", "várias", "poucos", "poucas", "diversos", "diversas", "alguns",
    "algumas",
];

/// *Haviam chegado*, *houveram de vir*: here *haver* is an auxiliary and does have a subject.
fn is_auxiliary(run: &Run, at: usize) -> bool {
    matches!(run.text(at + 1), "de" | "por")
        || run.after == Some('-')
        || (at + 1..run.words.len().min(at + 6)).any(|i| is_participle(run.text(i)))
}

pub fn check(context: Context, run: &Run) -> Vec<Lint> {
    (0..run.words.len())
        .filter_map(|at| {
            let counted = QUANTITIES.contains(&run.text(at + 1))
                || run.words.get(at + 1).is_some_and(is_number);
            let (verb, singular) = match run.text(at) {
                "houveram" => (at, "houve"),
                "haviam" if counted => (at, "havia"),
                "haverão" if counted => (at, "haverá"),
                "haver" if at > 0 => {
                    let before = run.text(at - 1);
                    (at - 1, AUXILIARIES.iter().find(|a| a.0 == before)?.1)
                }
                _ => return None,
            };
            if is_auxiliary(run, at) {
                return None;
            }
            let why = context.say(
                (
                    "No sentido de ‘existir’, ‘haver’ fica no singular",
                    "In the sense of “there is”, “haver” stays in the singular",
                ),
                singular,
            );
            Some(run.fix(verb, 1, singular, LintKind::Agreement, why))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    const RULE: &str = "PortugueseExistentialHaver";

    #[test]
    fn wrong() {
        for (wrong, right) in [
            ("Houveram problemas na obra.", "Houve problemas na obra."),
            (
                "Haviam muitas pessoas na sala.",
                "Havia muitas pessoas na sala.",
            ),
            ("Ali haviam três casas.", "Ali havia três casas."),
            ("Podem haver casos assim.", "Pode haver casos assim."),
            ("Vão haver mudanças.", "Vai haver mudanças."),
        ] {
            assert_fix(RULE, wrong, right);
        }
    }

    #[test]
    fn right() {
        for text in [
            "Haviam chegado cedo e haviam muitas vezes esperado.",
            "Os juízes houveram por bem adiar.",
            "Houve problemas e havia muitas pessoas.",
            "Eles podem haver recebido a carta.",
            "Os herdeiros vão haver-se com ele.",
        ] {
            assert_clean(RULE, text);
        }
    }
}
