//! Portuguese text parsers. After `plugin/src/parsers.rs` of sk-spell/harper-sk (Apache-2.0).

use std::sync::LazyLock;

use harper_core::lexing::{FoundToken, lex_english_token, lex_with, lex_word};
use harper_core::parsers::{Parser, condense_abbreviations};
use harper_core::{Punctuation, Span, Token, TokenKind};

/// Splits text into Portuguese words, numbers and punctuation.
///
/// These split the same way as in English, so the English lexer is reused, with one exception
/// (see [`lex_portuguese_token`]). An abbreviation is one word with its full stops.
#[derive(Clone, Copy)]
pub struct PlainPortuguese;

impl Parser for PlainPortuguese {
    fn parse(&self, source: &[char]) -> Vec<Token> {
        let mut tokens = lex_with(source, lex_portuguese_token);
        condense_abbreviations(&mut tokens, source, &ABBREVIATION_FORMS);
        split_abbreviations_ending_a_sentence(&mut tokens, source);
        tokens
    }

    /// Not English, so [`Document`](harper_core::Document) skips the English-only models.
    fn is_english(&self) -> bool {
        false
    }
}

/// Abbreviations written with full stops, as they are written inside a sentence. Also matched
/// with a capital first letter.
const ABBREVIATIONS: &[&str] = &[
    "a.C.", "al.", "art.", "arts.", "av.", "bibl.", "cap.", "caps.", "cf.", "cia.", "cx.", "d.",
    "d.C.", "ed.", "eng.", "etc.", "ex.", "exa.", "exma.", "exmo.", "fig.", "figs.", "fl.", "fls.",
    "gov.", "hab.", "ibid.", "i.e.", "id.", "jr.", "lda.", "ltda.", "máx.", "mín.", "n.", "obs.",
    "op.", "p.", "p.ex.", "pág.", "págs.", "pg.", "pp.", "prof.", "profa.", "profs.", "pt.", "r.",
    "s.", "s.a.", "séc.", "sécs.", "sr.", "sra.", "sras.", "srs.", "srta.", "dr.", "dra.", "dras.",
    "drs.", "s.f.f.", "tel.", "trad.", "v.", "v.g.", "vol.", "vols.", "vs.",
];

/// The abbreviations that often close a sentence as well (*maçãs, peras etc.*): before the end
/// of the text, a line break or a word with a capital, their full stop also ends the sentence.
/// The others are usually followed by a name (*dr. Sousa*), so they never do.
const MAY_END_A_SENTENCE: &[&str] = &[
    "a.C.", "al.", "cia.", "d.C.", "etc.", "jr.", "lda.", "ltda.", "s.a.", "s.f.f.",
];

/// [`ABBREVIATIONS`] and their forms with a capital first letter.
static ABBREVIATION_FORMS: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    let capitalized = ABBREVIATIONS.iter().map(|a| {
        let mut chars = a.chars();
        let first = chars.next().into_iter().flat_map(char::to_uppercase);
        let form: String = first.chain(chars).collect();
        &*Box::leak(form.into_boxed_str())
    });
    ABBREVIATIONS.iter().copied().chain(capitalized).collect()
});

/// Is `word` one of the abbreviations [`PlainPortuguese`] joins into one word?
pub fn is_abbreviation(word: &str) -> bool {
    word.ends_with('.') && ABBREVIATION_FORMS.contains(&word)
}

/// Give a sentence-closing abbreviation its last full stop back as a sentence end when what
/// follows starts a new sentence.
fn split_abbreviations_ending_a_sentence(tokens: &mut Vec<Token>, source: &[char]) {
    let mut out = Vec::with_capacity(tokens.len());
    for (i, token) in tokens.iter().enumerate() {
        let text: String = token.get_ch(source).iter().collect();
        let closes = token.kind.is_word()
            && text.ends_with('.')
            && MAY_END_A_SENTENCE.contains(&text.as_str())
            && starts_a_sentence(&tokens[i + 1..], source);
        if closes {
            let end = token.span.end;
            let mut word = token.clone();
            word.span = Span::new(token.span.start, end - 1);
            out.push(word);
            out.push(Token {
                span: Span::new(end - 1, end),
                kind: TokenKind::Punctuation(Punctuation::Period),
            });
        } else {
            out.push(token.clone());
        }
    }
    *tokens = out;
}

/// Do `rest`, the tokens after a full stop, begin a new sentence: nothing more, a line break, or
/// a word with a capital letter?
fn starts_a_sentence(rest: &[Token], source: &[char]) -> bool {
    match rest.iter().find(|t| !t.kind.is_space()) {
        None => true,
        Some(t) if t.kind.is_newline() || t.kind.is_paragraph_break() => true,
        Some(t) if t.kind.is_word() => t.get_ch(source)[0].is_uppercase(),
        _ => false,
    }
}

/// The English lexer, except that a word never ends in the middle of letters: it reads two ASCII
/// characters ending in `s` before any other letter as a word (Automattic/harper#774).
pub fn lex_portuguese_token(source: &[char]) -> FoundToken {
    let found = lex_english_token(source);
    let cut_inside_a_word = matches!(found.token, TokenKind::Word(_))
        && source
            .get(found.next_index)
            .is_some_and(|c| c.is_alphabetic());
    if cut_inside_a_word {
        lex_word(source).unwrap_or(found)
    } else {
        found
    }
}

#[cfg(test)]
mod tests {
    use harper_core::parsers::Parser;
    use harper_core::spell::MergedDictionary;
    use harper_core::{Document, TokenStringExt};

    use super::PlainPortuguese;

    fn words(text: &str) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        PlainPortuguese
            .parse(&chars)
            .into_iter()
            .filter(|t| t.kind.is_word())
            .map(|t| t.get_ch(&chars).iter().collect())
            .collect()
    }

    fn sentences(text: &str) -> usize {
        let chars: Vec<char> = text.chars().collect();
        Document::new_from_chars(chars.into(), &PlainPortuguese, &MergedDictionary::new())
            .iter_sentences()
            .count()
    }

    #[test]
    fn an_abbreviation_is_one_word() {
        assert_eq!(
            words("O Sr. Silva, a Dra. Sousa etc. no séc. passado."),
            [
                "O", "Sr.", "Silva", "a", "Dra.", "Sousa", "etc.", "no", "séc.", "passado"
            ]
        );
    }

    #[test]
    fn an_abbreviation_ends_a_sentence_only_when_it_can() {
        assert_eq!(sentences("Falei com o dr. Sousa ontem."), 1);
        assert_eq!(sentences("Maçãs, peras etc. são frutas."), 1);
        assert_eq!(sentences("Maçãs, peras etc. Isto são frutas."), 2);
    }

    #[test]
    fn accents_and_apostrophes_stay_inside_words() {
        assert_eq!(
            words("às órfãos d'água ação ideia"),
            ["às", "órfãos", "d'água", "ação", "ideia"]
        );
    }
}
