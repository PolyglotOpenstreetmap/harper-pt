//! Prepares what the crate includes. The Weir part is after `plugin/build.rs` of
//! sk-spell/harper-sk (Apache-2.0).
//!
//! - `lexicon.fst`: every word form of both dialects in one FST map (a compact automaton that is
//!   searched where it lies), with one bit per property, see `BITS`;
//! - the frequency classes as a second FST map, kept apart because their licence is another;
//! - the suggestion hints and hyphen patterns of the two dictionaries;
//! - the Weir rules in `src/linting/weir_rules/`, once with English messages and once with the
//!   Portuguese ones (`messagePt`, `descriptionPt`), and one test per rule.

#[path = "build/affixes.rs"]
mod affixes;

use std::collections::HashSet;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// The properties in the values of `lexicon.fst`. `src/spell/mod.rs` has the same numbers.
const BRAZIL: u8 = 1;
const PORTUGAL: u8 = 2;
/// Right in Brazil or Portugal, but never suggested there.
const HIDDEN_IN_BRAZIL: u8 = 4;
const HIDDEN_IN_PORTUGAL: u8 = 8;
const INFINITIVE: u8 = 16;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/affixes.rs");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let data = Path::new("../data");

    let mut forms = Forms::default();
    for (dialect, known, hidden) in [
        ("pt-BR", BRAZIL, HIDDEN_IN_BRAZIL),
        ("pt-PT", PORTUGAL, HIDDEN_IN_PORTUGAL),
    ] {
        let dir = data.join(dialect);
        let annotations: Value =
            serde_json::from_str(&read(&dir.join("annotations.json"))).unwrap();
        let affixes = affixes::Affixes::parse(&annotations);
        let words = read(&dir.join("dictionary.dict"));
        let forbidden = read(&dir.join("forbidden.txt"));
        let forbidden: HashSet<&str> = lines(&forbidden).collect();
        // The first line is the number of entries.
        let entries = words.split_once('\n').unwrap().1;
        for entry in lines(entries) {
            affixes.expand(entry, |form| {
                if !forbidden.contains(form) {
                    forms.add(form, known);
                }
            });
        }
        for word in lines(&read(&dir.join("nosuggest.txt"))) {
            forms.add(word, hidden);
        }
        let hints = serde_json::json!({
            "suggestions": annotations["suggestions"], "breaks": annotations["breaks"]
        });
        fs::write(out.join(format!("{dialect}.json")), hints.to_string()).unwrap();
    }
    for word in lines(&read(&data.join("infinitives.txt"))) {
        forms.add(word, INFINITIVE);
    }
    forms.write(&out.join("lexicon.fst"));

    frequency(&read(&data.join("frequency/classes.tsv")), &out);
    weir_rules(&out);
}

fn read(path: &Path) -> String {
    println!("cargo:rerun-if-changed={}", path.display());
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
}

/// Word forms with their bits, all in one string: there are over ten million of them.
#[derive(Default)]
struct Forms {
    text: String,
    /// Start, length and bits of each.
    all: Vec<(u32, u8, u8)>,
}

impl Forms {
    fn add(&mut self, form: &str, bits: u8) {
        let start = self.text.len().try_into().unwrap();
        self.text.push_str(form);
        self.all.push((start, form.len().try_into().unwrap(), bits));
    }

    fn write(mut self, path: &Path) {
        let text = &self.text;
        let form = |&(start, len, _): &(u32, u8, u8)| {
            &text.as_bytes()[start as usize..start as usize + len as usize]
        };
        self.all.sort_unstable_by(|a, b| form(a).cmp(form(b)));
        let file = std::io::BufWriter::new(fs::File::create(path).unwrap());
        let mut builder = fst::MapBuilder::new(file).unwrap();
        for same in self.all.chunk_by(|a, b| form(a) == form(b)) {
            let bits = same.iter().fold(0, |bits, f| bits | f.2);
            builder.insert(form(&same[0]), bits.into()).unwrap();
        }
        builder.finish().unwrap();
    }
}

/// `word<TAB>class in Brazil<TAB>class in Portugal` lines as an FST map to `4 * Brazil + Portugal`.
fn frequency(text: &str, out: &Path) {
    let mut rows: Vec<(&str, u64)> = lines(text)
        .map(|line| {
            let [word, brazil, portugal] = line.split('\t').collect::<Vec<_>>()[..] else {
                panic!("not three columns: {line}");
            };
            let class = |c: &str| c.parse::<u64>().unwrap();
            (word, 4 * class(brazil) + class(portugal))
        })
        .collect();
    rows.sort_unstable();
    let map = fst::Map::from_iter(rows).unwrap();
    fs::write(out.join("frequency.fst"), map.into_fst().into_inner()).unwrap();
}
fn weir_rules(out: &Path) {
    let dir = Path::new("src/linting/weir_rules");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "weir"))
        .collect();
    files.sort();

    let mut table = String::from("&[\n");
    let mut tests = String::new();
    for file in &files {
        let name = file.file_stem().unwrap().to_str().unwrap();
        let english = read(file);
        let portuguese = in_portuguese(name, &english);
        writeln!(table, "    ({name:?}, {portuguese:?}, {english:?}),").unwrap();
        writeln!(
            tests,
            "#[test]\n#[allow(non_snake_case)]\nfn {name}() {{ super::run_tests({name:?}); }}"
        )
        .unwrap();
    }
    table.push(']');
    fs::write(out.join("weir_rules.rs"), table).unwrap();
    fs::write(out.join("weir_tests.rs"), tests).unwrap();
}

/// The rule with its Portuguese message and description in place of the English ones.
fn in_portuguese(name: &str, source: &str) -> String {
    let line_of = |key: &str| {
        source
            .lines()
            .find(|l| l.starts_with(&format!("let {key} ")))
            .unwrap_or_else(|| panic!("{name}.weir has no `let {key} \"...\"`"))
    };
    ["message", "description"]
        .iter()
        .fold(source.to_owned(), |text, key| {
            let portuguese = line_of(&format!("{key}Pt")).replacen(&format!("{key}Pt"), key, 1);
            text.replacen(line_of(key), &portuguese, 1)
        })
}
