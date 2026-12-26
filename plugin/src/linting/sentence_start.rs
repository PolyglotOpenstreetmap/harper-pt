//! `PortugueseSentenceStart`: a sentence that starts with a small letter after a sentence that
//! clearly ended.
//!
//! Only a full stop counts. `?` and `!` also stand inside a sentence, after a quotation (*Vens?
//! perguntou ela*) or in a name.

use std::sync::Arc;

use harper_core::Document;
use harper_core::linting::{Lint, LintKind, Linter};

use super::common::{Run, lint, replace, runs};
use crate::messages::MessageLanguage;
use crate::parsers::is_abbreviation;
use crate::spell::Lexicon;
use crate::spell::words::{capitalize, is_correct};

/// Words that are also abbreviations with a full stop (*54,3 seg.*, *Gen. de Brigada*). The full
/// stop after one says nothing about the end of the sentence.
const ALSO_ABBREVIATIONS: &[&str] = &[
    "art", "cap", "cia", "col", "com", "gen", "mar", "max", "min", "nov", "out", "seg", "set",
    "sol", "tel", "ten", "vol",
];

pub struct PortugueseSentenceStart {
    lexicon: Arc<Lexicon>,
    language: MessageLanguage,
}

impl PortugueseSentenceStart {
    pub fn new(lexicon: Arc<Lexicon>, language: MessageLanguage) -> Self {
        Self { lexicon, language }
    }

    /// Does `run` end in a full stop that really ends a sentence, not in that of an
    /// abbreviation, an initial or a number?
    fn is_finished(&self, run: &Run) -> bool {
        run.after == Some('.')
            && run.words.last().is_some_and(|w| {
                w.text.chars().count() > 2
                    && !w.is_digits()
                    && !is_abbreviation(&w.written)
                    && !ALSO_ABBREVIATIONS.contains(&w.text.as_str())
                    && is_correct(&self.lexicon, &w.written)
            })
    }
}

impl Linter for PortugueseSentenceStart {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let runs = runs(document);
        runs.windows(2)
            .filter(|pair| self.is_finished(&pair[0]))
            .filter_map(|pair| {
                let end = pair[0].words.last()?.span.end;
                let first = &pair[1].words[0];
                let after = source.get(first.span.end);
                // The full stop and one or more spaces are all there is between them.
                let follows = source[end + 1..first.span.start].iter().all(|c| *c == ' ')
                    && end + 1 < first.span.start;
                // `iPhone`, `meu-ficheiro`, `exemplo.pt`, `a)`: written so on purpose.
                let ordinary = first.text == first.written
                    && first.text.starts_with(char::is_alphabetic)
                    && !after.is_some_and(|c| matches!(c, '-' | '.' | ')' | '/' | '_'))
                    && !is_abbreviation(&first.written)
                    && is_correct(&self.lexicon, &first.written);
                (follows && ordinary).then(|| {
                    lint(
                        first.span,
                        LintKind::Capitalization,
                        self.language
                            .pick(
                                "A frase começa com letra maiúscula.",
                                "A sentence starts with a capital letter.",
                            )
                            .to_owned(),
                        vec![replace(&capitalize(&first.written))],
                    )
                })
            })
            .collect()
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Procura frases que começam com letra minúscula.",
            "Finds sentences that start with a small letter.",
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn sentence_start() {
        let rule = "PortugueseSentenceStart";
        assert_fix(
            rule,
            "Chegou a casa. depois saiu.",
            "Chegou a casa. Depois saiu.",
        );
        assert_fix(rule, "Está frio. é inverno.", "Está frio. É inverno.");
        for text in [
            "Chegou a casa. Depois saiu.",
            "Maçãs, peras etc. são frutas.",
            "Ainda vens? perguntou ela.",
            "Correu em 54,3 seg. sem erros.",
            "Falei com J. de Sousa no bloco 3. ao sol.",
            "Veja casa.pt e o resto.",
            "um título sem maiúscula",
        ] {
            assert_clean(rule, text);
        }
    }
}
