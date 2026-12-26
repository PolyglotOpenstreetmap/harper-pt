//! Pronouns and their verbs.
//!
//! - `PortugueseMimInfinitive`: *para mim fazer* for *para eu fazer*;
//! - `PortugueseSubjectVerb`: *a gente vamos*, *nós vai*.

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run};
use crate::spell::is_infinitive;

/// In *é difícil para mim fazer isso* the infinitive is the subject and *mim* is right. These
/// words before *para mim* say that it may be so.
const JUDGEMENTS: &[&str] = &[
    "é",
    "foi",
    "era",
    "será",
    "seria",
    "fosse",
    "for",
    "ser",
    "sendo",
    "são",
    "fica",
    "ficou",
    "parece",
    "pareceu",
    "torna",
    "tornou",
    "difícil",
    "fácil",
    "impossível",
    "possível",
    "importante",
    "necessário",
    "melhor",
    "pior",
    "bom",
    "bem",
    "mal",
    "ruim",
    "ótimo",
    "óptimo",
    "suficiente",
    "bastante",
    "basta",
    "bastava",
    "custa",
    "custou",
    "resta",
    "restou",
    "sobra",
    "cabe",
    "importa",
    "interessa",
    "prazer",
    "honra",
];

pub fn check_mim(context: Context, run: &Run) -> Vec<Lint> {
    // At the start, *Para mim viajar é tudo* only lacks a comma.
    (1..run.words.len())
        .filter(|&at| run.reads(at, "para mim") && is_infinitive(run.text(at + 2)))
        .filter(|&at| !(0..at).any(|i| JUDGEMENTS.contains(&run.text(i))))
        .map(|at| {
            let why = context.say(
                (
                    "O sujeito do verbo é ‘eu’, não ‘mim’",
                    "The subject of the verb is “eu”, not “mim”",
                ),
                "para eu",
            );
            run.fix(at, 2, "para eu", LintKind::Grammar, why)
        })
        .collect()
}

/// (with *nós*, with *a gente*). The second must not be a form of *nós* as well, nor the first a
/// noun.
const VERBS: &[(&str, &str)] = &[
    ("vamos", "vai"),
    ("somos", "é"),
    ("temos", "tem"),
    ("estamos", "está"),
    ("fomos", "foi"),
    ("éramos", "era"),
    ("tínhamos", "tinha"),
    ("estávamos", "estava"),
    ("fazemos", "faz"),
    ("fizemos", "fez"),
    ("podemos", "pode"),
    ("queremos", "quer"),
    ("sabemos", "sabe"),
    ("precisamos", "precisa"),
    ("vemos", "vê"),
    ("falamos", "fala"),
    ("ficamos", "fica"),
    ("gostamos", "gosta"),
    ("chegamos", "chega"),
    ("trabalhamos", "trabalha"),
    ("moramos", "mora"),
];

/// What may stand between the pronoun and its verb.
const ADVERBS: &[&str] = &["não", "já", "só", "também", "sempre", "nunca", "ainda"];

/// What may stand before a subject. After anything else (*entre nós*, *com a gente*) the
/// pronoun may not be one.
const BEFORE_A_SUBJECT: &[&str] = &[
    "que", "e", "mas", "quando", "se", "porque", "como", "onde", "então", "aí", "agora", "hoje",
    "amanhã", "ontem", "depois",
];

pub fn check_subject(context: Context, run: &Run) -> Vec<Lint> {
    (0..run.words.len())
        .filter(|&at| run.opens(at) || BEFORE_A_SUBJECT.contains(&run.text_before(at)))
        .filter_map(|at| {
            let a_gente = run.reads(at, "a gente");
            let after = match run.text(at) {
                "nós" => at + 1,
                _ if a_gente => at + 2,
                _ => return None,
            };
            let verb = after + usize::from(ADVERBS.contains(&run.text(after)));
            let word = run.text(verb);
            let right = if a_gente {
                VERBS.iter().find(|v| v.0 == word)?.1
            } else {
                // *Nós é que*, *a ideia que nós era cara*.
                VERBS
                    .iter()
                    .find(|v| v.1 == word && !matches!(word, "é" | "era"))?
                    .0
            };
            let why = if a_gente {
                (
                    "Com ‘a gente’ o verbo fica no singular",
                    "“A gente” takes a verb in the singular",
                )
            } else {
                (
                    "Com ‘nós’ o verbo fica no plural",
                    "“Nós” takes a verb in the plural",
                )
            };
            Some(run.fix(verb, 1, right, LintKind::Agreement, context.say(why, right)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn mim() {
        let rule = "PortugueseMimInfinitive";
        assert_fix(
            rule,
            "Trouxe o livro para mim ler.",
            "Trouxe o livro para eu ler.",
        );
        assert_fix(
            rule,
            "Deixaram isto para mim fazer.",
            "Deixaram isto para eu fazer.",
        );
        for text in [
            "É difícil para mim fazer isso.",
            "Para mim viajar é tudo.",
            "Trouxe o livro para mim.",
            "Trouxe o livro para eu ler.",
        ] {
            assert_clean(rule, text);
        }
    }

    #[test]
    fn subject() {
        let rule = "PortugueseSubjectVerb";
        assert_fix(rule, "A gente vamos à praia.", "A gente vai à praia.");
        assert_fix(
            rule,
            "Acho que a gente não podemos ir.",
            "Acho que a gente não pode ir.",
        );
        assert_fix(rule, "Nós vai amanhã.", "Nós vamos amanhã.");
        for text in [
            "A gente vai à praia e nós vamos também.",
            "Nós é que pagamos.",
            "Entre nós está tudo bem.",
            "Falou com a gente.",
        ] {
            assert_clean(rule, text);
        }
    }
}
