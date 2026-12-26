//! How common a Portuguese word form is, in four coarse classes for each country. Adapted from
//! sk-spell/harper-sk (`plugin/src/spell/frequency.rs`, Apache-2.0).
//!
//! The classes come from `data/frequency/classes.tsv` (CC BY-SA 4.0, derived from the
//! OpenSubtitles frequency lists; see `data/frequency/README.md`), which `build.rs` turns into
//! an FST map.

use std::sync::LazyLock;

use fst::Map;

use super::Dialect;

static CLASSES: LazyLock<Map<&'static [u8]>> = LazyLock::new(|| {
    Map::new(&include_bytes!(concat!(env!("OUT_DIR"), "/frequency.fst"))[..])
        .expect("the frequency classes built by build.rs")
});

/// How common `word` is: 3 for the most frequent forms, then 2 and 1, and 0 for a form that is
/// rare or not listed. Letter case is ignored.
pub fn frequency_class(word: &str, dialect: Dialect) -> u8 {
    let both = CLASSES.get(word.to_lowercase()).unwrap_or(0) as u8;
    match dialect {
        Dialect::Brazilian => both / 4,
        Dialect::European => both % 4,
    }
}

#[cfg(test)]
mod tests {
    use super::{Dialect, frequency_class};

    #[test]
    fn common_words_outrank_rare_ones() {
        let class = |word| frequency_class(word, Dialect::Brazilian);
        assert_eq!(class("não"), 3);
        assert_eq!(class("Não"), 3);
        assert!(class("casa") > class("casula"));
        assert_eq!(class("qxzqxzqxzqxz"), 0);
    }

    #[test]
    fn each_country_has_its_own() {
        assert!(frequency_class("trem", Dialect::Brazilian) > 1);
        assert!(
            frequency_class("comboio", Dialect::European)
                > frequency_class("comboio", Dialect::Brazilian)
        );
    }
}
