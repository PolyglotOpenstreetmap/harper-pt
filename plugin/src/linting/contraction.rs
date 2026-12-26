//! `PortugueseContraction`: *em o* for *no*, *de ele* for *dele*, *por a* for *pela*.
//!
//! Before the subject of an infinitive the two stay apart (*o facto de ele ter vindo*), so
//! nothing is reported when an infinitive follows, or a comma behind which there may be one.

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run};
use crate::spell::is_infinitive;

const CONTRACTIONS: &[(&str, &str, &str)] = &[
    ("em", "n", ""),
    ("de", "d", ""),
    // Only the articles: *por ele* stays.
    ("por", "pel", "article"),
];

const ARTICLES: &[&str] = &["o", "a", "os", "as"];
const PRONOUNS: &[&str] = &[
    "ele", "ela", "eles", "elas", "este", "esta", "estes", "estas", "esse", "essa", "esses",
    "essas", "aquele", "aquela", "aqueles", "aquelas", "isto", "isso", "aquilo",
];

/// *Fazer*, *fazerem*, *fazermos*, *fazeres*.
fn is_personal_infinitive(word: &str) -> bool {
    is_infinitive(word)
        || ["em", "mos", "es", "des"]
            .iter()
            .filter_map(|end| word.strip_suffix(end))
            // *Sair*, but *saírem*.
            .any(|stem| is_infinitive(&stem.replace("ír", "ir")))
}

pub fn check(context: Context, run: &Run) -> Vec<Lint> {
    if matches!(
        run.after,
        Some(',' | '-' | '(' | '"' | '“' | '«' | '—' | '–')
    ) {
        return Vec::new();
    }
    (0..run.words.len().saturating_sub(1))
        .filter_map(|at| {
            let (_, start, only) = CONTRACTIONS.iter().find(|c| c.0 == run.text(at))?;
            let next = &run.words[at + 1];
            let word = next.text.as_str();
            let is_article = ARTICLES.contains(&word);
            // `Em Os Lusíadas`, `de A a Z`; an article has a noun after it.
            if next.is_capitalized()
                || !(is_article || (only.is_empty() && PRONOUNS.contains(&word)))
                || (is_article && run.text(at + 2).chars().count() < 3)
                || (at + 2..run.words.len()).any(|i| is_personal_infinitive(run.text(i)))
            {
                return None;
            }
            let fixed = format!("{start}{word}");
            let why = context.say(
                (
                    "Estas duas palavras contraem-se",
                    "These two words are written as one",
                ),
                &fixed,
            );
            Some(run.fix(at, 2, &fixed, LintKind::Grammar, why))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    const RULE: &str = "PortugueseContraction";

    #[test]
    fn wrong() {
        for (wrong, right) in [
            ("Moro em a cidade.", "Moro na cidade."),
            ("A casa de ele é grande.", "A casa dele é grande."),
            ("Passou por a porta.", "Passou pela porta."),
            ("Em este caso não.", "Neste caso não."),
        ] {
            assert_fix(RULE, wrong, right);
        }
    }

    #[test]
    fn right() {
        for text in [
            "Apesar de ele ter chegado cedo.",
            "O facto de os alunos saírem cedo.",
            "Por o governo não querer.",
            "Pensou em o convidar.",
            "O facto de o governo, segundo a imprensa, ter caído.",
            "Lemos em Os Lusíadas.",
            "Vai de A a Z.",
            "Fez isto por ele.",
        ] {
            assert_clean(RULE, text);
        }
    }
}
