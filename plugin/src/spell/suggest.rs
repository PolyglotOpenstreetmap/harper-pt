//! What someone may have meant by a misspelled word.

use fst::raw::{Fst, Node};

use super::frequency::frequency_class;
use super::words::{capitalize, has_pronoun, is_correct};
use super::{Dialect, FORMS, Lexicon};

/// Nothing longer gets suggestions: looking for them gets expensive with the length.
const MAX_LEN: usize = 40;

/// What a missing accent costs (*voce*). It is what goes wrong most.
const ACCENT: usize = 1;
/// What a letter less, more or different costs, and two swapped.
const LETTER: usize = 2;

impl Lexicon {
    /// The words nearest to `word`, the likeliest first, spelled in lowercase except for names.
    pub fn suggestions(&self, word: &str, count: usize) -> Vec<String> {
        let lexicon = self;
        let small = word.to_lowercase();
        let letters: Vec<char> = small.chars().collect();
        if letters.len() > MAX_LEN {
            return Vec::new();
        }
        let mut found: Vec<(String, usize)> = Vec::new();
        // The same letters with other capitals: *lisboa*.
        let titled: Vec<String> = small.split('-').map(capitalize).collect();
        for name in [capitalize(&small), titled.join("-")] {
            if lexicon.has(&name) {
                found.push((name, 0));
            }
        }
        found.extend(lost_letter(lexicon, &small).into_iter().map(|w| (w, 0)));
        found.extend(other_accent(lexicon, &small).into_iter().map(|w| (w, 0)));
        found.extend(replaced(lexicon, &small));
        let mut near = Search::run(lexicon, &letters, LETTER + ACCENT);
        if near.len() < count && letters.len() > 4 {
            near = Search::run(lexicon, &letters, 2 * LETTER);
        }
        found.extend(near.into_iter().filter_map(|(candidate, cost)| {
            match candidate.contains('-') && !small.contains('-') {
                false => Some((candidate, cost)),
                // A hyphen is worth adding when it is all that is missing (*guardachuva*).
                true => (candidate.replace('-', "") == small).then_some((candidate, 0)),
            }
        }));

        if !found.iter().any(|(c, _)| c.contains('-')) {
            found.extend(split(lexicon, &small));
        }

        // A common word may be a little further off than a rare one, and what no one uses is last.
        found.sort_by_cached_key(|(candidate, cost)| {
            let class = candidate
                .split(' ')
                .map(|w| frequency_class(w, lexicon.dialect()))
                .min()
                .unwrap_or(0);
            (
                2 * cost + 3 - usize::from(class),
                candidate.contains(' '),
                candidate.clone(),
            )
        });
        let mut out: Vec<String> = Vec::new();
        for (candidate, _) in found {
            let same = |kept: &String| kept.to_lowercase() == candidate.to_lowercase();
            if out.len() < count
                && candidate != word
                && !lexicon.hides(&candidate)
                && !out.iter().any(same)
            {
                out.push(candidate);
            }
        }
        out
    }
}

/// The corrections of the dictionary's replacement table (REP), phrases included. It has mistakes
/// that people often make, and some whole words, for which it is surely right.
fn replaced(lexicon: &Lexicon, word: &str) -> Vec<(String, usize)> {
    let mut found = Vec::new();
    for (from, to) in &lexicon.dialect().hints().replacements {
        for (at, _) in word.match_indices(from.as_str()) {
            let fixed = [&word[..at], &to.replace('_', " "), &word[at + from.len()..]].concat();
            let cost = match () {
                () if from == word => 0,
                // Any letter may lack a space after it.
                () if from.chars().count() == 1 && fixed.contains(' ') => LETTER + ACCENT,
                () => ACCENT,
            };
            // *Fazer-lo* is no phrase that wants a space.
            if fixed != word
                && !(fixed.contains(' ') && has_pronoun(word))
                // Parts that are right do not make a word: *m-enas*.
                && (word.contains('-') || !fixed.contains('-') || lexicon.has(&fixed))
                && fixed.split(' ').all(|w| {
                    is_correct(lexicon, w)
                        && (w == fixed || frequency_class(w, lexicon.dialect()) > 0)
                })
            {
                found.push((fixed, cost));
            }
        }
    }
    found
}

/// *Fazer-lo* → *fazê-lo*, *compra-los* → *comprá-los*, *partir-la* → *parti-la*.
fn lost_letter(lexicon: &Lexicon, word: &str) -> Option<String> {
    let (verb, pronoun) = word.split_once('-').filter(|(_, p)| p.starts_with('l'))?;
    let verb = verb.strip_suffix('r').unwrap_or(verb);
    let accented = [('a', 'á'), ('e', 'ê'), ('i', 'i'), ('u', 'u')];
    let (_, vowel) = accented.iter().find(|(v, _)| verb.ends_with(*v))?;
    let fixed = format!("{}{vowel}-{pronoun}", &verb[..verb.len() - 1]);
    is_correct(lexicon, &fixed).then_some(fixed)
}

/// *Bebê* and *econômico* in Portugal, *bebé* and *económico* in Brazil: one country's accent in
/// the other.
fn other_accent(lexicon: &Lexicon, word: &str) -> Option<String> {
    let fixed = match lexicon.dialect() {
        Dialect::Brazilian => word.replace('é', "ê").replace('ó', "ô"),
        Dialect::European => word.replace('ê', "é").replace('ô', "ó"),
    };
    (fixed != word && is_correct(lexicon, &fixed)).then_some(fixed)
}

/// Small words that people write onto the next one: *apartir*, *derepente*, *porisso*.
const SMALL: &[&str] = &[
    "a", "o", "e", "de", "em", "com", "por", "se", "no", "na", "do", "da", "ao", "um", "uma",
    "que", "para", "sem",
];

/// Two words written as one: *apartir*. That is likely when the second is a long one, and a
/// coincidence when both are short.
fn split(lexicon: &Lexicon, word: &str) -> Option<(String, usize)> {
    word.char_indices()
        .skip(1)
        .map(|(at, _)| word.split_at(at))
        .find(|(a, b)| {
            SMALL.contains(a) && b.chars().count() > 1 && frequency_class(b, lexicon.dialect()) >= 2
        })
        .map(|(a, b)| {
            let is_long = b.chars().count() > 4;
            let cost = if is_long { ACCENT } else { LETTER + ACCENT };
            (format!("{a} {b}"), cost)
        })
}

/// `c` without its accent or cedilla.
fn plain(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'ê' | 'è' | 'ë' => 'e',
        'í' | 'î' | 'ì' | 'ï' => 'i',
        'ó' | 'ô' | 'õ' | 'ò' | 'ö' => 'o',
        'ú' | 'û' | 'ù' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        c => c,
    }
}

/// A walk through the lexicon that gives up a branch once it costs more than `limit`.
struct Search<'a> {
    lexicon: &'a Lexicon,
    fst: &'a Fst<&'static [u8]>,
    word: &'a [char],
    limit: usize,
    /// The letters down to the current branch, and what each beginning of `word` costs there.
    path: Vec<char>,
    rows: Vec<Vec<usize>>,
    found: Vec<(String, usize)>,
}

impl<'a> Search<'a> {
    fn run(lexicon: &'a Lexicon, word: &'a [char], limit: usize) -> Vec<(String, usize)> {
        let fst = FORMS.as_fst();
        let mut search = Self {
            lexicon,
            fst,
            word,
            limit,
            path: Vec::new(),
            rows: vec![(0..=word.len()).map(|i| i * LETTER).collect()],
            found: Vec::new(),
        };
        search.visit(&fst.root(), &mut Vec::new());
        search.found
    }

    /// Go on from `node`; `bytes` are those of a letter begun but not complete.
    fn visit(&mut self, node: &Node, bytes: &mut Vec<u8>) {
        for transition in node.transitions() {
            bytes.push(transition.inp);
            let next = self.fst.node(transition.addr);
            match std::str::from_utf8(bytes) {
                Err(_) => self.visit(&next, bytes),
                // A verb with a pronoun (*dar-lhe*) is no correction of a word without a hyphen, and
                // most forms of the lexicon are such: go on only if all else is right so far.
                Ok("-") if !self.word.contains(&'-') && !self.word.starts_with(&self.path) => {}
                Ok(letter) => {
                    self.step(letter.chars().next().unwrap());
                    let row = &self.rows[self.rows.len() - 1];
                    if row.iter().min().is_some_and(|&least| least <= self.limit) {
                        let cost = row[self.word.len()];
                        if next.is_final() && cost <= self.limit {
                            let form: String = self.path.iter().collect();
                            if self.lexicon.has(&form) {
                                self.found.push((form, cost));
                            }
                        }
                        self.visit(&next, &mut Vec::new());
                    }
                    self.rows.pop();
                    self.path.pop();
                }
            }
            bytes.pop();
        }
    }

    /// Add `letter` to the path and work out its row.
    fn step(&mut self, letter: char) {
        // A name is as near as its lowercase.
        let small = letter.to_lowercase().next().unwrap_or(letter);
        let above = &self.rows[self.rows.len() - 1];
        let mut row = Vec::with_capacity(above.len());
        row.push(above[0] + LETTER);
        for (i, &written) in self.word.iter().enumerate() {
            let change = if written == small {
                0
            } else if plain(written) == plain(small) {
                ACCENT
            } else {
                LETTER
            };
            let mut cost = (above[i] + change)
                .min(above[i + 1] + LETTER)
                .min(row[i] + LETTER);
            let swapped = i > 0
                && self.path.last().is_some_and(|&p| p == written)
                && self.word[i - 1] == small
                && written != small;
            if swapped {
                cost = cost.min(self.rows[self.rows.len() - 2][i - 1] + LETTER);
            }
            row.push(cost);
        }
        self.path.push(letter);
        self.rows.push(row);
    }
}
