//! The Portuguese dictionaries: every word form of both, what is right in which country, and
//! hints for suggestions.
//!
//! Harper's own dictionaries keep each form in memory. Portuguese has over ten million, because
//! the source lists every verb with every pronoun (*dar-lhe-ia*), so the forms are kept as an
//! automaton that shares their beginnings and ends. It is part of the module and is searched
//! where it lies.

pub mod frequency;
mod suggest;
pub mod words;

use std::collections::HashSet;
use std::sync::LazyLock;

use fst::Map;
use serde::Deserialize;

/// The properties of a form in `lexicon.fst`, as `build.rs` writes them.
const BRAZIL: u64 = 1;
const PORTUGAL: u64 = 2;
const HIDDEN_IN_BRAZIL: u64 = 4;
const HIDDEN_IN_PORTUGAL: u64 = 8;
const INFINITIVE: u64 = 16;

static FORMS: LazyLock<Map<&'static [u8]>> = LazyLock::new(|| {
    Map::new(&include_bytes!(concat!(env!("OUT_DIR"), "/lexicon.fst"))[..])
        .expect("the lexicon built by build.rs")
});

/// Which country's spelling to check. Without a request for one it is Brazil's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dialect {
    #[default]
    Brazilian,
    European,
}

impl Dialect {
    /// The id of the dialect in the plugin's `PluginInfo`.
    pub fn id(self) -> &'static str {
        match self {
            Self::Brazilian => "Brazilian",
            Self::European => "European",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        [Self::Brazilian, Self::European]
            .into_iter()
            .find(|d| d.id() == id)
    }

    fn other(self) -> Self {
        match self {
            Self::Brazilian => Self::European,
            Self::European => Self::Brazilian,
        }
    }

    fn known(self) -> u64 {
        match self {
            Self::Brazilian => BRAZIL,
            Self::European => PORTUGAL,
        }
    }

    fn hidden(self) -> u64 {
        match self {
            Self::Brazilian => HIDDEN_IN_BRAZIL,
            Self::European => HIDDEN_IN_PORTUGAL,
        }
    }

    fn hints(self) -> &'static Hints {
        static BRAZILIAN: LazyLock<Hints> =
            LazyLock::new(|| Hints::parse(include_str!(concat!(env!("OUT_DIR"), "/pt-BR.json"))));
        static EUROPEAN: LazyLock<Hints> =
            LazyLock::new(|| Hints::parse(include_str!(concat!(env!("OUT_DIR"), "/pt-PT.json"))));
        match self {
            Self::Brazilian => &BRAZILIAN,
            Self::European => &EUROPEAN,
        }
    }

    /// The forms of the dialect in alphabetical order, from `after` on (not included), without
    /// the verbs with a pronoun, which are most of them.
    pub fn forms_after(self, after: Option<&str>, limit: usize) -> Vec<String> {
        use fst::{IntoStreamer, Streamer};
        let range = match after {
            Some(form) => FORMS.range().gt(form),
            None => FORMS.range(),
        };
        let mut stream = range.into_stream();
        let mut forms = Vec::new();
        while forms.len() < limit
            && let Some((form, bits)) = stream.next()
        {
            let form = std::str::from_utf8(form).unwrap();
            if bits & self.known() != 0 && !words::has_pronoun(form) {
                forms.push(form.to_owned());
            }
        }
        forms
    }
}

/// What the source dictionaries say besides their words.
struct Hints {
    /// What people write and what it should be (REP), `_` standing for a space.
    replacements: Vec<(String, String)>,
    /// What may be split off at a hyphen (BREAK), the rest being a word: `^ex-`, `-chave$`.
    breaks: Vec<String>,
}

impl Hints {
    fn parse(json: &str) -> Self {
        #[derive(Deserialize)]
        struct Suggestions {
            rep: Vec<(String, String)>,
        }
        #[derive(Deserialize)]
        struct Source {
            suggestions: Suggestions,
            breaks: Vec<String>,
        }
        let source: Source = serde_json::from_str(json).expect("the hints built by build.rs");
        Self {
            replacements: source.suggestions.rep,
            breaks: source.breaks,
        }
    }
}

fn bits(form: &str) -> u64 {
    FORMS.get(form).unwrap_or(0)
}

/// Is `word`, in lowercase, an infinitive and neither a feminine noun nor an adjective?
pub fn is_infinitive(word: &str) -> bool {
    bits(word) & INFINITIVE != 0
}

/// The words that are right for one request: those of a dialect and the user's own.
#[derive(Clone, Default)]
pub struct Lexicon {
    dialect: Dialect,
    user: HashSet<String>,
}

impl Lexicon {
    pub fn new(dialect: Dialect, user: impl IntoIterator<Item = String>) -> Self {
        Self {
            dialect,
            user: user.into_iter().collect(),
        }
    }

    pub fn dialect(&self) -> Dialect {
        self.dialect
    }

    /// Is `form` a word, spelled exactly so?
    fn has(&self, form: &str) -> bool {
        bits(form) & self.dialect.known() != 0 || self.user.contains(form)
    }

    /// Is `form` right, but not to be suggested (coarse words, foreign words, abbreviations)?
    fn hides(&self, form: &str) -> bool {
        bits(form) & self.dialect.hidden() != 0
    }

    /// Is `form` spelled so in the other country only?
    pub fn is_of_the_other_dialect(&self, form: &str) -> bool {
        let other = Self::new(self.dialect.other(), []);
        !words::is_correct(self, form) && words::is_correct(&other, form)
    }
}
