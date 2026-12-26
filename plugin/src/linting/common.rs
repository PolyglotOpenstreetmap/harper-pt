//! What the hand-written rules share.

use harper_core::linting::{Lint, LintKind, Linter, Suggestion};
use harper_core::{Document, Span, TokenKind};

use crate::messages::MessageLanguage;
use crate::spell::Dialect;
use crate::spell::words::{capitalize, normalize};

pub fn lint(span: Span<char>, kind: LintKind, message: String, fixes: Vec<Suggestion>) -> Lint {
    Lint {
        span,
        lint_kind: kind,
        message,
        suggestions: fixes,
        priority: 31,
    }
}

pub fn replace(text: &str) -> Suggestion {
    Suggestion::ReplaceWith(text.chars().collect())
}

/// A word or a number of a [`Run`].
pub struct Word {
    pub span: Span<char>,
    /// As it was written.
    pub written: String,
    /// In lowercase.
    pub text: String,
}

impl Word {
    pub fn is_capitalized(&self) -> bool {
        self.written.starts_with(char::is_uppercase)
    }

    pub fn is_digits(&self) -> bool {
        self.text.starts_with(|c: char| c.is_ascii_digit())
    }
}

/// Words with nothing but spaces between them, and the marks around them.
pub struct Run {
    pub words: Vec<Word>,
    /// The character right before the first word, spaces skipped; `None` at the start of the text
    /// or of a paragraph.
    pub before: Option<char>,
    /// Likewise after the last word.
    pub after: Option<char>,
}

impl Run {
    /// The word at `at` in lowercase, or an empty text when there is none.
    pub fn text(&self, at: usize) -> &str {
        self.words.get(at).map_or("", |w| &w.text)
    }

    /// The word before `at`, likewise.
    pub fn text_before(&self, at: usize) -> &str {
        at.checked_sub(1).map_or("", |i| self.text(i))
    }

    /// Does the word at `at` begin a clause, as far as the marks tell?
    pub fn opens(&self, at: usize) -> bool {
        at == 0 && self.before != Some('-')
    }

    /// Do the words from `at` on read `phrase`?
    pub fn reads(&self, at: usize, phrase: &str) -> bool {
        phrase
            .split(' ')
            .enumerate()
            .all(|(i, word)| self.text(at + i) == word)
    }

    /// A lint that writes `fixed` for the `count` words from `at` on, with a capital if they had
    /// one.
    pub fn fix(&self, at: usize, count: usize, fixed: &str, kind: LintKind, why: String) -> Lint {
        let fixed = if self.words[at].is_capitalized() {
            capitalize(fixed)
        } else {
            fixed.to_owned()
        };
        let span = Span::new(
            self.words[at].span.start,
            self.words[at + count - 1].span.end,
        );
        lint(span, kind, why, vec![replace(&fixed)])
    }
}

/// The [`Run`]s of `document`.
pub fn runs(document: &Document) -> Vec<Run> {
    let source = document.get_source();
    let mut runs = Vec::new();
    let mut words: Vec<Word> = Vec::new();
    let mut before = None;
    for token in document.get_tokens() {
        if token.kind.is_space() {
            continue;
        }
        if token.kind.is_word() || token.kind.is_number() {
            let written = normalize(&document.get_span_content_str(&token.span));
            words.push(Word {
                span: token.span,
                text: written.to_lowercase(),
                written,
            });
            continue;
        }
        let mark = match token.kind {
            TokenKind::Newline(_) | TokenKind::ParagraphBreak => None,
            _ => source.get(token.span.start).copied(),
        };
        if !words.is_empty() {
            runs.push(Run {
                words: std::mem::take(&mut words),
                before,
                after: mark,
            });
        }
        before = mark;
    }
    if !words.is_empty() {
        runs.push(Run {
            words,
            before,
            after: None,
        });
    }
    runs
}

/// What a rule needs to know besides the text.
#[derive(Clone, Copy)]
pub struct Context {
    pub language: MessageLanguage,
    pub dialect: Dialect,
}

impl Context {
    /// `why`, in Portuguese or English, and what to write instead.
    pub fn say(self, why: (&str, &str), fixed: &str) -> String {
        match self.language {
            MessageLanguage::Portuguese => format!("{}: ‘{fixed}’.", why.0),
            MessageLanguage::English => format!("{}: “{fixed}”.", why.1),
        }
    }
}

/// A rule that looks at one [`Run`] at a time.
pub struct RunRule {
    pub context: Context,
    pub check: fn(Context, &Run) -> Vec<Lint>,
    pub description: &'static str,
}

impl Linter for RunRule {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        runs(document)
            .iter()
            .flat_map(|run| (self.check)(self.context, run))
            .collect()
    }

    fn description(&self) -> &str {
        self.description
    }
}

/// Mostly a participle: *feito*, *chegados*, *vista*.
pub fn is_participle(word: &str) -> bool {
    const IRREGULAR: &[&str] = &[
        "aberto",
        "aceito",
        "coberto",
        "descoberto",
        "dito",
        "eleito",
        "entregue",
        "escrito",
        "expulso",
        "feito",
        "ganho",
        "gasto",
        "impresso",
        "morto",
        "pago",
        "posto",
        "preso",
        "pronto",
        "proposto",
        "satisfeito",
        "solto",
        "visto",
        "vindo",
    ];
    let singular = word.strip_suffix('s').unwrap_or(word);
    let masculine = match singular.strip_suffix('a') {
        Some(stem) => format!("{stem}o"),
        None => singular.to_owned(),
    };
    masculine.ends_with("ado")
        || masculine.ends_with("ido")
        || masculine.ends_with("ído")
        || IRREGULAR.contains(&masculine.as_str())
}

/// *dois*, *vinte*, *10*: a number larger than one.
pub fn is_number(word: &Word) -> bool {
    const NUMBERS: &[&str] = &[
        "dois",
        "duas",
        "três",
        "quatro",
        "cinco",
        "seis",
        "sete",
        "oito",
        "nove",
        "dez",
        "onze",
        "doze",
        "treze",
        "catorze",
        "quatorze",
        "quinze",
        "vinte",
        "trinta",
        "quarenta",
        "cinquenta",
        "sessenta",
        "setenta",
        "oitenta",
        "noventa",
        "cem",
    ];
    word.is_digits() || NUMBERS.contains(&word.text.as_str())
}

/// *anos*, *dia*: is `word` a stretch of time?
pub fn is_time_unit(word: &str) -> bool {
    [
        "ano", "anos", "mês", "meses", "dia", "dias", "semana", "semanas", "hora", "horas",
        "minuto", "minutos", "segundos", "século", "séculos", "década", "décadas",
    ]
    .contains(&word)
}
