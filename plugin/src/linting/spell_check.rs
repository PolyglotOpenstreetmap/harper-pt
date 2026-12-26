//! `PortugueseSpellCheck`: words the dictionary of the chosen country does not have.

use std::collections::HashMap;
use std::sync::Arc;

use harper_core::linting::{Lint, LintKind, Linter, Suggestion};
use harper_core::{Document, Span, Token};

use super::spacing::UNITS;
use crate::messages::MessageLanguage;
use crate::parsers::is_abbreviation;
use crate::spell::words::{capitalize, is_correct, is_one_with_its_hyphens, normalize};
use crate::spell::{Dialect, Lexicon};

const MAX_SUGGESTIONS: usize = 5;
/// How many unknown words to remember the suggestions for.
const MAX_KNOWN: usize = 5_000;

pub struct PortugueseSpellCheck {
    lexicon: Arc<Lexicon>,
    language: MessageLanguage,
    /// The suggestions found so far. A text is checked again after every change, mostly with the
    /// same unknown words, and looking for suggestions is what takes the time.
    known: HashMap<String, Vec<String>>,
}

impl PortugueseSpellCheck {
    pub fn new(lexicon: Arc<Lexicon>, language: MessageLanguage) -> Self {
        Self {
            lexicon,
            language,
            known: HashMap::new(),
        }
    }

    fn message(&self, word: &str, suggestions: &[String]) -> String {
        let listed = suggestions.join(", ");
        let elsewhere = self.lexicon.is_of_the_other_dialect(word);
        match self.language {
            MessageLanguage::Portuguese => {
                let what = match (elsewhere, self.lexicon.dialect()) {
                    (false, _) => format!("‘{word}’ não está no dicionário."),
                    (true, Dialect::Brazilian) => {
                        format!("‘{word}’ está no dicionário de Portugal, mas não no do Brasil.")
                    }
                    (true, Dialect::European) => {
                        format!("‘{word}’ está no dicionário do Brasil, mas não no de Portugal.")
                    }
                };
                match suggestions {
                    [] => what,
                    _ => format!("{what} Seria: {listed}?"),
                }
            }
            MessageLanguage::English => {
                let what = match (elsewhere, self.lexicon.dialect()) {
                    (false, _) => format!("“{word}” is not in the dictionary."),
                    (true, Dialect::Brazilian) => {
                        format!("“{word}” is in the dictionary of Portugal, not in that of Brazil.")
                    }
                    (true, Dialect::European) => {
                        format!("“{word}” is in the dictionary of Brazil, not in that of Portugal.")
                    }
                };
                match suggestions {
                    [] => what,
                    _ => format!("{what} Did you mean: {listed}?"),
                }
            }
        }
    }

    /// The likeliest corrections of `word`, with its capitals.
    fn suggestions(&self, word: &str) -> Vec<String> {
        let word = normalize(word);
        let capitalized = word.starts_with(char::is_uppercase);
        let all_caps = word.chars().count() > 1 && !word.chars().any(char::is_lowercase);
        self.lexicon
            .suggestions(&word, MAX_SUGGESTIONS)
            .into_iter()
            .map(|s| match (all_caps, capitalized) {
                (true, _) => s.to_uppercase(),
                (_, true) => capitalize(&s),
                _ => s,
            })
            .collect()
    }

    /// May the word at `span` be left alone, on its own?
    fn is_accepted(&self, source: &[char], span: Span<char>) -> bool {
        let text = |start, end| source[start..end].iter().collect::<String>();
        let word = text(span.start, span.end);
        // `1.º`, `20 h`, `J. Silva`.
        word.chars().count() == 1
            || ["nº", "nª", "Nº"].contains(&word.as_str())
            || (UNITS.contains(&word.as_str()) || word == "min")
                && source[..span.start]
                    .iter()
                    .rfind(|c| !c.is_whitespace())
                    .is_some_and(char::is_ascii_digit)
            // A name for a thing, not a word: `A4`, `B12`, `3D`.
            || word.contains(|c: char| c.is_ascii_digit())
            || is_correct(&self.lexicon, &word)
            || is_abbreviation(&word)
            // The parser gave the full stop back as the end of the sentence.
            || (source.get(span.end) == Some(&'.')
                && is_abbreviation(&text(span.start, span.end + 1)))
    }
}

/// Runs of words and numbers joined by hyphens: *guarda-chuva*, *dar-lhe-ia*, or one word.
fn chains(tokens: &[Token]) -> Vec<Vec<&Token>> {
    let mut chains: Vec<Vec<&Token>> = Vec::new();
    let mut tied = false;
    for (i, token) in tokens.iter().enumerate() {
        let is_part = token.kind.is_word() || token.kind.is_number();
        if is_part {
            match chains.last_mut() {
                Some(chain) if tied => chain.push(token),
                _ => chains.push(vec![token]),
            }
        }
        // A hyphen ties two parts only when it touches both.
        tied = token.kind.is_hyphen()
            && i > 0
            && (tokens[i - 1].kind.is_word() || tokens[i - 1].kind.is_number());
    }
    chains
}

impl Linter for PortugueseSpellCheck {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let mut lints = Vec::new();
        for chain in chains(document.get_tokens()) {
            let whole: Span<char> = Span::new(chain[0].span.start, chain[chain.len() - 1].span.end);
            let text = document.get_span_content_str(&whole);
            if chain.len() > 1 && is_correct(&self.lexicon, &text) {
                continue;
            }
            let mut wrong: Vec<Span<char>> = chain
                .iter()
                .filter(|t| t.kind.is_word() && !self.is_accepted(source, t.span))
                .map(|t| t.span)
                .collect();
            if chain.len() > 1 && is_one_with_its_hyphens(&text) {
                wrong = vec![whole];
            }
            for span in wrong {
                let word = document.get_span_content_str(&span);
                if self.known.len() > MAX_KNOWN {
                    self.known.clear();
                }
                let suggestions = match self.known.get(&word) {
                    Some(found) => found.clone(),
                    None => {
                        let found = self.suggestions(&word);
                        self.known.insert(word.to_string(), found.clone());
                        found
                    }
                };
                lints.push(Lint {
                    span,
                    lint_kind: LintKind::Spelling,
                    message: self.message(&word, &suggestions),
                    suggestions: suggestions
                        .iter()
                        .map(|s| Suggestion::ReplaceWith(s.chars().collect()))
                        .collect(),
                    priority: 20,
                });
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Procura erros de ortografia, segundo o dicionário do Brasil ou o de Portugal.",
            "Finds misspellings, by the dictionary of Brazil or that of Portugal.",
        )
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::PortugueseSpellCheck;
    use crate::linting::testing::{assert_clean, assert_clean_in};
    use crate::messages::MessageLanguage;
    use crate::spell::Dialect::{self, Brazilian, European};
    use crate::spell::Lexicon;

    const RULE: &str = "PortugueseSpellCheck";

    fn first(dialect: Dialect, word: &str) -> Option<String> {
        let lexicon = Arc::new(Lexicon::new(dialect, []));
        PortugueseSpellCheck::new(lexicon, MessageLanguage::Portuguese)
            .suggestions(word)
            .into_iter()
            .next()
    }

    #[test]
    fn correct_text_is_clean() {
        for text in [
            "Dar-lhe-ia a mão, se pudesse fazê-lo com calma.",
            "O ex-ministro comprou uma couve-flor e um copo d’água.",
            "A palavra-chave é ‘você’, disse o Sr. Silva em São Paulo.",
            "Começa às 20 h, no 1.º andar, e dura 90 min.",
            "Tem 10 anos, 3D e um A4 no bolso, etc.",
        ] {
            assert_clean(RULE, text);
        }
        assert_clean_in(
            European,
            RULE,
            "O facto económico dá-nos ânimo, disse o António.",
        );
    }

    #[test]
    fn the_likely_word_comes_first() {
        for (wrong, right) in [
            ("voce", "você"),
            ("nao", "não"),
            ("concerteza", "com certeza"),
            ("excessão", "exceção"),
            ("Brazil", "Brasil"),
            ("fazer-lo", "fazê-lo"),
            ("compra-los", "comprá-los"),
            ("económico", "econômico"),
            ("apartir", "a partir"),
            ("menas", "menos"),
            ("infra-estrutura", "infraestrutura"),
            ("guardachuva", "guarda-chuva"),
            ("Derepente", "De repente"),
            ("porisso", "por isso"),
        ] {
            assert_eq!(first(Brazilian, wrong).as_deref(), Some(right), "{wrong}");
        }
        for (wrong, right) in [
            ("econômico", "económico"),
            ("bebê", "bebé"),
            ("acção", "ação"),
            ("lisboa", "Lisboa"),
        ] {
            assert_eq!(first(European, wrong).as_deref(), Some(right), "{wrong}");
        }
    }
}
