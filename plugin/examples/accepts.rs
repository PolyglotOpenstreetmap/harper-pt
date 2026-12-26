//! `accepts DIALECT FILE` prints the words of a file, one per line, that the spell check of that
//! dialect (`pt-BR` or `pt-PT`) does not accept. `scripts/check_data.py coverage` compares the
//! answer with hunspell's.

use harper_pt::spell::words::is_correct;
use harper_pt::spell::{Dialect, Lexicon};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dialect, path] = &args[..] else {
        panic!("usage: accepts pt-BR|pt-PT FILE")
    };
    let lexicon = Lexicon::new(
        match dialect.as_str() {
            "pt-BR" => Dialect::Brazilian,
            "pt-PT" => Dialect::European,
            other => panic!("no dialect {other}"),
        },
        [],
    );
    for word in std::fs::read_to_string(path).unwrap().lines() {
        if !is_correct(&lexicon, word) {
            println!("{word}");
        }
    }
}
