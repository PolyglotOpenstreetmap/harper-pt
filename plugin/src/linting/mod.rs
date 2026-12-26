//! Portuguese linters.

mod common;
mod confusions;
mod contraction;
mod crase;
mod existence;
mod month;
mod porque;
mod pronouns;
mod repeated_word;
mod sentence_start;
mod spacing;
mod spell_check;
mod time;
mod weir_rules;

use std::sync::Arc;

use harper_core::linting::{Lint, LintGroup};

use common::{Context, Run, RunRule};

use crate::messages::MessageLanguage;
use crate::spell::Lexicon;

type Check = fn(Context, &Run) -> Vec<Lint>;

/// The rules that look at one [`Run`] at a time: `(name, check, description in Portuguese, in
/// English)`.
const RUN_RULES: &[(&str, Check, &str, &str)] = &[
    (
        "PortugueseCrase",
        crase::check,
        "Procura ‘à’ onde não pode haver crase, como em ‘à partir de’ e ‘à ele’.",
        "Finds “à” where there is no article for the accent to stand for, as in “à partir de”.",
    ),
    (
        "PortugueseTimeAgo",
        time::check_ago,
        "Procura ‘a dois anos atrás’ em vez de ‘há dois anos’.",
        "Finds “a dois anos atrás” in place of “há dois anos”.",
    ),
    (
        "PortugueseRedundantAgo",
        time::check_redundant,
        "Procura ‘há dois anos atrás’, em que ‘atrás’ sobra.",
        "Finds “há dois anos atrás”, where “atrás” is not needed.",
    ),
    (
        "PortugueseTimeElapsed",
        time::check_elapsed,
        "Procura ‘fazem dois anos que’ em vez de ‘faz dois anos que’.",
        "Finds “fazem dois anos que” in place of “faz dois anos que”.",
    ),
    (
        "PortugueseExistentialHaver",
        existence::check,
        "Procura ‘houveram problemas’ e ‘podem haver’, em que ‘haver’ devia estar no singular.",
        "Finds “houveram problemas” and “podem haver”, where the verb should be singular.",
    ),
    (
        "PortugueseMimInfinitive",
        pronouns::check_mim,
        "Procura ‘para mim fazer’ em vez de ‘para eu fazer’.",
        "Finds “para mim fazer” in place of “para eu fazer”.",
    ),
    (
        "PortugueseSubjectVerb",
        pronouns::check_subject,
        "Procura ‘a gente vamos’ e ‘nós vai’.",
        "Finds “a gente vamos” and “nós vai”.",
    ),
    (
        "PortugueseContraction",
        contraction::check,
        "Procura ‘em o’, ‘de ele’ e ‘por a’ em vez de ‘no’, ‘dele’ e ‘pela’.",
        "Finds “em o”, “de ele” and “por a” in place of “no”, “dele” and “pela”.",
    ),
    (
        "PortuguesePorque",
        porque::check,
        "Distingue ‘porque’, ‘por que’, ‘por quê’ e ‘porquê’ onde só um está certo.",
        "Tells “porque”, “por que”, “por quê” and “porquê” apart where only one is right.",
    ),
    (
        "PortugueseMalMau",
        confusions::check_mal,
        "Procura ‘mal humor’, ‘mau educado’ e outras trocas de ‘mal’ e ‘mau’.",
        "Finds “mal humor”, “mau educado” and other mix-ups of “mal” and “mau”.",
    ),
    (
        "PortugueseMasMais",
        confusions::check_mas,
        "Procura trocas de ‘mas’ e ‘mais’, como ‘mas ou menos’.",
        "Finds mix-ups of “mas” and “mais”, such as “mas ou menos”.",
    ),
    (
        "PortugueseMeia",
        confusions::check_meia,
        "Procura ‘meia cansada’ em vez de ‘meio cansada’.",
        "Finds “meia cansada” in place of “meio cansada”.",
    ),
    (
        "PortugueseParticiple",
        confusions::check_participle,
        "Procura ‘tinha chego’ e ‘tinha trago’.",
        "Finds “tinha chego” and “tinha trago”.",
    ),
    (
        "PortugueseMonth",
        month::check,
        "Procura meses com maiúscula em datas.",
        "Finds months with a capital letter in dates.",
    ),
    (
        "PortugueseRepeatedWord",
        repeated_word::check,
        "Procura pequenas palavras repetidas por engano, como ‘de de’.",
        "Finds small words typed twice by accident, such as “de de”.",
    ),
];

/// Every Portuguese linter, all enabled, checking words against `lexicon` and writing its
/// messages in `language`.
pub fn new_curated_portuguese(lexicon: Arc<Lexicon>, language: MessageLanguage) -> LintGroup {
    let context = Context {
        language,
        dialect: lexicon.dialect(),
    };
    let mut group = LintGroup::empty();
    group.merge_from(weir_rules::lint_group(language));
    for &(name, check, portuguese, english) in RUN_RULES {
        let description = language.pick(portuguese, english);
        group.add(
            name,
            RunRule {
                context,
                check,
                description,
            },
        );
    }
    group.add(
        "PortugueseSpellCheck",
        spell_check::PortugueseSpellCheck::new(lexicon.clone(), language),
    );
    group.add(
        "PortugueseSpacing",
        spacing::PortugueseSpacing::new(language),
    );
    group.add(
        "PortugueseNumberUnit",
        spacing::PortugueseNumberUnit::new(language),
    );
    group.add(
        "PortugueseSentenceStart",
        sentence_start::PortugueseSentenceStart::new(lexicon, language),
    );
    group.set_all_rules_to(Some(true));
    group
}

/// The themes the rules are listed under in a host's settings: `(label, description, rules)`.
/// Portuguese, because the host asks for them before it says which language its interface uses.
pub const RULE_GROUPS: &[(&str, &str, &[&str])] = &[
    (
        "Ortografia",
        "Palavras que não estão no dicionário.",
        &["PortugueseSpellCheck"],
    ),
    (
        "Gramática",
        "Crase, contrações, concordância e formas verbais.",
        &[
            "PortugueseCrase",
            "PortugueseContraction",
            "PortugueseSubjectVerb",
            "PortugueseMimInfinitive",
            "PortugueseExistentialHaver",
            "PortugueseTimeElapsed",
            "PortugueseTimeAgo",
            "PortugueseParticiple",
        ],
    ),
    (
        "Palavras que se confundem",
        "Palavras que soam de forma parecida e expressões fixas.",
        &[
            "PortuguesePorque",
            "PortugueseMalMau",
            "PortugueseMasMais",
            "PortugueseMeia",
            "PortugueseRedundantAgo",
            "AFimDe",
            "AMeuVer",
            "AToa",
            "AsPressas",
            "EmCimaDe",
            "EntreMim",
            "GrossoModo",
            "MeioDiaEMeia",
            "NoEntanto",
            "PerdaDeTempo",
            "PorCausaQue",
        ],
    ),
    (
        "Espaços e maiúsculas",
        "Espaços, palavras repetidas, unidades, meses e o início da frase.",
        &[
            "PortugueseSpacing",
            "PortugueseNumberUnit",
            "PortugueseRepeatedWord",
            "PortugueseSentenceStart",
            "PortugueseMonth",
        ],
    ),
];

/// The names the rules are listed under in a host's settings, `(rule, label)`.
pub const RULE_LABELS: &[(&str, &str)] = &[
    ("PortugueseSpellCheck", "Erros de ortografia"),
    ("PortugueseCrase", "‘À’ sem razão para crase"),
    ("PortugueseContraction", "‘No’ em vez de ‘em o’"),
    ("PortugueseSubjectVerb", "‘A gente vai’, ‘nós vamos’"),
    ("PortugueseMimInfinitive", "‘Para eu fazer’"),
    ("PortugueseExistentialHaver", "‘Haver’ no singular"),
    ("PortugueseTimeElapsed", "‘Faz dois anos’"),
    ("PortugueseTimeAgo", "‘Há’ para tempo passado"),
    ("PortugueseRedundantAgo", "‘Há … atrás’"),
    ("PortugueseParticiple", "‘Tinha chegado’"),
    ("PortuguesePorque", "Porque, por que, por quê, porquê"),
    ("PortugueseMalMau", "Mal e mau"),
    ("PortugueseMasMais", "Mas e mais"),
    ("PortugueseMeia", "‘Meio cansada’"),
    ("PortugueseSpacing", "Espaços e pontuação"),
    ("PortugueseNumberUnit", "Espaço entre número e unidade"),
    ("PortugueseRepeatedWord", "Palavras repetidas"),
    ("PortugueseSentenceStart", "Maiúscula no início da frase"),
    ("PortugueseMonth", "Meses com minúscula"),
    ("AFimDe", "A fim de"),
    ("AMeuVer", "A meu ver"),
    ("AToa", "À toa"),
    ("AsPressas", "Às pressas"),
    ("EmCimaDe", "Em cima de"),
    ("EntreMim", "Entre mim e"),
    ("GrossoModo", "Grosso modo"),
    ("MeioDiaEMeia", "Meio-dia e meia"),
    ("NoEntanto", "No entanto"),
    ("PerdaDeTempo", "Perda de tempo"),
    ("PorCausaQue", "‘Porque’ em vez de ‘por causa que’"),
];

#[cfg(test)]
mod testing {
    use std::sync::Arc;

    use harper_core::Document;
    use harper_core::linting::{Lint, Linter};
    use harper_core::spell::MutableDictionary;

    use super::new_curated_portuguese;
    use crate::messages::MessageLanguage;
    use crate::parsers::PlainPortuguese;
    use crate::spell::{Dialect, Lexicon};

    /// What the rule `rule` alone finds.
    fn lints(dialect: Dialect, rule: &str, text: &str) -> Vec<Lint> {
        let lexicon = Arc::new(Lexicon::new(dialect, []));
        let mut group = new_curated_portuguese(lexicon, MessageLanguage::Portuguese);
        assert!(group.contains_key(rule), "no rule {rule}");
        group.set_all_rules_to(Some(false));
        group.config.set_rule_enabled(rule, true);
        group.lint(&Document::new(
            text,
            &PlainPortuguese,
            &MutableDictionary::new(),
        ))
    }

    /// Applying the first suggestion of every lint in `text` gives `expected`.
    #[track_caller]
    pub fn assert_fix_in(dialect: Dialect, rule: &str, text: &str, expected: &str) {
        let mut lints = lints(dialect, rule, text);
        assert!(!lints.is_empty(), "nothing found in: {text}");
        lints.sort_by_key(|l| std::cmp::Reverse(l.span.start));
        let mut fixed: Vec<char> = text.chars().collect();
        for lint in &lints {
            lint.suggestions[0].apply(lint.span, &mut fixed);
        }
        assert_eq!(fixed.iter().collect::<String>(), expected);
    }

    #[track_caller]
    pub fn assert_clean_in(dialect: Dialect, rule: &str, text: &str) {
        let found: Vec<String> = lints(dialect, rule, text)
            .into_iter()
            .map(|l| l.message)
            .collect();
        assert!(found.is_empty(), "{text}: {found:?}");
    }

    #[track_caller]
    pub fn assert_fix(rule: &str, text: &str, expected: &str) {
        assert_fix_in(Dialect::Brazilian, rule, text, expected);
    }

    #[track_caller]
    pub fn assert_clean(rule: &str, text: &str) {
        assert_clean_in(Dialect::Brazilian, rule, text);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use super::{RULE_GROUPS, RULE_LABELS, new_curated_portuguese};
    use crate::messages::MessageLanguage;
    use crate::spell::Lexicon;

    #[test]
    fn every_rule_has_one_group_one_label_and_a_description() {
        for language in [MessageLanguage::Portuguese, MessageLanguage::English] {
            let group = new_curated_portuguese(Arc::new(Lexicon::default()), language);
            let rules: BTreeSet<&str> = group.iter_keys().collect();
            let grouped: Vec<&str> = RULE_GROUPS.iter().flat_map(|g| g.2).copied().collect();
            assert_eq!(grouped.len(), rules.len());
            assert_eq!(grouped.into_iter().collect::<BTreeSet<_>>(), rules);
            assert_eq!(RULE_LABELS.len(), rules.len());
            assert_eq!(
                RULE_LABELS.iter().map(|l| l.0).collect::<BTreeSet<_>>(),
                rules
            );
            assert!(group.all_descriptions().values().all(|d| !d.is_empty()));
        }
    }
}
