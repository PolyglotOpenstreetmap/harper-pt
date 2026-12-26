//! Is a word, as someone wrote it, spelled correctly?

use super::{Dialect, Lexicon};

/// The apostrophe, for which some keyboards and editors write other characters, as the
/// dictionaries spell it.
pub fn normalize(word: &str) -> String {
    word.replace(['’', '‘', 'ʼ', '＇'], "'")
}

/// Pronouns that follow a verb after a hyphen (*dá-me*, *dar-lhe-ia*, *fazê-lo*).
const PRONOUNS: &[&str] = &[
    "me", "te", "se", "lhe", "nos", "vos", "lhes", "o", "a", "os", "as", "lo", "la", "los", "las",
    "no", "na", "nas", "mo", "ma", "mos", "mas", "to", "ta", "tos", "tas", "lho", "lha", "lhos",
    "lhas",
];

/// Written for *o* and *a* after a verb that loses its last letter for it: *fazê-lo*, not
/// *fazer-lo*.
const AFTER_A_LOST_LETTER: &[&str] = &["lo", "la", "los", "las"];

/// Does `word` have a pronoun after a hyphen?
pub fn has_pronoun(word: &str) -> bool {
    word.split('-')
        .skip(1)
        .any(|p| PRONOUNS.contains(&p.to_lowercase().as_str()))
}

/// What is no word alone but may begin one with a hyphen, besides what the dictionaries list.
const PREFIXES: &[&str] = &[
    "afro", "alto", "além", "anglo", "aquém", "austro", "baixo", "bem", "ex", "euro", "franco",
    "germano", "greco", "hiper", "hispano", "ibero", "indo", "inter", "ítalo", "latino", "luso",
    "mal", "nipo", "não", "pan", "pós", "pré", "pró", "quase", "recém", "sem", "sino", "sob",
    "sócio", "sub", "super", "vice",
];

/// These have a hyphen only before *h* and before the vowel they end in: *anti-herói*,
/// *micro-ondas*, but *antiaéreo* and *infraestrutura*.
const JOINED_PREFIXES: &[&str] = &[
    "anti", "arqui", "auto", "co", "contra", "extra", "infra", "intra", "macro", "maxi", "mega",
    "micro", "mini", "multi", "neo", "pseudo", "semi", "sobre", "supra", "tele", "ultra",
];

/// Does the prefix `part` keep its hyphen before `next`?
fn keeps_hyphen(part: &str, next: &str) -> bool {
    next.starts_with(|c: char| c == 'h' || c.is_uppercase() || part.ends_with(c))
}

/// *Autoestrada*, *antissocial*: the two as one word, with *r* and *s* doubled.
fn joined(prefix: &str, next: &str) -> String {
    match next.chars().next() {
        Some(c @ ('r' | 's')) => format!("{prefix}{c}{next}"),
        _ => format!("{prefix}{next}"),
    }
}

/// Must the parts of `word` be judged together, because the join itself may be the mistake?
/// (*fazer-lo*, *infra-estrutura*)
pub fn is_one_with_its_hyphens(word: &str) -> bool {
    has_pronoun(word)
        || word
            .split('-')
            .zip(word.split('-').skip(1))
            .any(|(part, next)| {
                JOINED_PREFIXES.contains(&part.to_lowercase().as_str()) && !keeps_hyphen(part, next)
            })
}

/// Is `word`, which may have hyphens, right? Of a word with a pronoun the list has every right
/// form; others are right when their parts are (*político-cultural*).
pub fn is_correct(lexicon: &Lexicon, word: &str) -> bool {
    let word = normalize(word);
    if is_listed(lexicon, &word) || is_right_elision(lexicon, &word) {
        return true;
    }
    let parts: Vec<&str> = word.split('-').collect();
    if parts.len() == 1 || parts.contains(&"") {
        return false;
    }
    if splits_as_listed(lexicon, &word) {
        return true;
    }
    if has_pronoun(&word) {
        return lexicon.dialect() == Dialect::European && is_right_enclisis(lexicon, &parts);
    }
    parts.iter().enumerate().all(|(i, part)| {
        let next = parts.get(i + 1);
        if let Some(next) = next
            && JOINED_PREFIXES.contains(&part.to_lowercase().as_str())
        {
            // Without the joined word in the list there is nothing to suggest instead.
            return keeps_hyphen(part, next) || !is_listed(lexicon, &joined(part, next));
        }
        is_listed(lexicon, part)
            || is_right_elision(lexicon, part)
            || part.chars().count() == 1
            || part.chars().any(|c| c.is_ascii_digit())
            || (next.is_some() && PREFIXES.contains(&part.to_lowercase().as_str()))
    })
}

/// Is `word` in the list, with a capitalization that fits how it is written there?
fn is_listed(lexicon: &Lexicon, word: &str) -> bool {
    lexicon.has(word)
        || lower_initial(word).is_some_and(|w| lexicon.has(&w))
        || (is_all_caps(word) && {
            let small = word.to_lowercase();
            let titled: Vec<String> = small.split('-').map(capitalize).collect();
            [&small, &capitalize(&small), &titled.join("-")]
                .iter()
                .any(|w| lexicon.has(w))
        })
}

/// *d'água*, *n'Os Lusíadas*: a small word that lost its vowel before a right one.
fn is_right_elision(lexicon: &Lexicon, word: &str) -> bool {
    word.split_once('\'').is_some_and(|(before, after)| {
        ["d", "n", "l", "m", "t", "pel"].contains(&before.to_lowercase().as_str())
            && is_listed(lexicon, after)
    })
}

/// The Brazilian dictionary says what may be split off at a hyphen: *ex-*, *vice-*, *-chave*.
fn splits_as_listed(lexicon: &Lexicon, word: &str) -> bool {
    lexicon.dialect().hints().breaks.iter().any(|pattern| {
        let rest = match pattern.strip_suffix('$') {
            Some(end) => word.strip_suffix(end),
            None => word.strip_prefix(pattern.trim_start_matches('^')),
        };
        rest.is_some_and(|rest| is_correct(lexicon, rest))
    })
}

/// The Portuguese dictionary leaves verbs with a pronoun to the splitting at hyphens (*dá-me*),
/// which is fine as long as the verb does not change for the pronoun.
fn is_right_enclisis(lexicon: &Lexicon, parts: &[&str]) -> bool {
    let changes = parts[1..]
        .iter()
        .any(|p| AFTER_A_LOST_LETTER.contains(&p.to_lowercase().as_str()));
    // *dá-lo-ia* has the verb without its last letter, which is checked with the letter.
    let split_future = parts.len() > 2 && !PRONOUNS.contains(&parts[parts.len() - 1]);
    let verb = parts[0];
    let small = verb.to_lowercase();
    let verb_is_right = if changes && split_future {
        let whole = small
            .strip_suffix('á')
            .map(|s| format!("{s}ar"))
            .or_else(|| small.strip_suffix('ê').map(|s| format!("{s}er")))
            .unwrap_or_else(|| format!("{small}r"));
        lexicon.has(&whole)
    } else if changes {
        // *pedi-lo*, *destruí-lo*. Of the other verbs the vowel gets an accent and the list has
        // the form; without one (*compra-lo*) it is nearly always a mistake for it.
        small
            .strip_suffix(['i', 'í'])
            .is_some_and(|stem| lexicon.has(&format!("{stem}ir")))
    } else {
        // *Lavamos* loses its s: *lavamo-nos*.
        let loses_s = parts[1] == "nos" && small.ends_with("mos");
        (is_listed(lexicon, verb) && !loses_s)
            || (parts[1] == "nos" && lexicon.has(&format!("{small}s")))
    };
    verb_is_right
        && parts[1..]
            .iter()
            .all(|p| is_listed(lexicon, p) || PRONOUNS.contains(p))
}

fn is_all_caps(word: &str) -> bool {
    word.chars().any(char::is_alphabetic) && !word.chars().any(char::is_lowercase)
}

/// `word` with a lowercase initial, if it has a capital one and no other.
fn lower_initial(word: &str) -> Option<String> {
    let mut chars = word.chars();
    let first = chars.next().filter(|c| c.is_uppercase())?;
    Some(first.to_lowercase().chain(chars).collect())
}

/// `word` with a capital initial.
pub fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    let first = chars.next().into_iter().flat_map(char::to_uppercase);
    first.chain(chars).collect()
}

#[cfg(test)]
mod tests {
    use super::{Dialect, Lexicon, is_correct};

    #[track_caller]
    fn check(dialect: Dialect, right: &[&str], wrong: &[&str]) {
        let lexicon = Lexicon::new(dialect, []);
        for word in right {
            assert!(is_correct(&lexicon, word), "{word}");
        }
        for word in wrong {
            assert!(!is_correct(&lexicon, word), "{word}");
        }
    }

    #[test]
    fn capitals_and_apostrophes() {
        for dialect in [Dialect::Brazilian, Dialect::European] {
            check(
                dialect,
                &[
                    "casa",
                    "Casa",
                    "CASA",
                    "Lisboa",
                    "LISBOA",
                    "d'água",
                    "d’água",
                ],
                &["cAsa", "voçe", "d'augua"],
            );
        }
    }

    #[test]
    fn the_two_countries() {
        check(
            Dialect::Brazilian,
            &["econômico", "fato", "bebê", "Antônio"],
            &["económico", "António"],
        );
        check(
            Dialect::European,
            &["económico", "facto", "bebé", "António"],
            &["econômico", "bebê", "Antônio"],
        );
    }

    #[test]
    fn pronouns() {
        for dialect in [Dialect::Brazilian, Dialect::European] {
            check(
                dialect,
                &[
                    "fazê-lo",
                    "comprá-los",
                    "Dar-lhe-ia",
                    "vende-se",
                    "dá-me",
                    "lavamo-nos",
                    "dão-no",
                    "fá-lo-ia",
                    "tê-lo-ia",
                    "pedi-lo",
                    "destruí-la",
                ],
                &["fazer-lo", "faze-lo", "compra-los", "lavamos-nos"],
            );
        }
    }

    #[test]
    fn hyphens() {
        check(
            Dialect::Brazilian,
            &[
                "ex-ministro",
                "palavra-chave",
                "guarda-chuva",
                "político-cultural",
                "Rio-Santos",
                "micro-ondas",
                "anti-herói",
            ],
            &[
                "ex-minsitro",
                "político-cultrual",
                "infra-estrutura",
                "co-autoria",
            ],
        );
    }

    #[test]
    fn user_words() {
        let lexicon = Lexicon::new(Dialect::Brazilian, ["qwyrtex".to_owned()]);
        assert!(is_correct(&lexicon, "Qwyrtex"));
    }
}
