//! Lints text natively, with the same findings as the module: `lint_text DIALECT FILE` prints one
//! line per finding (`rule<TAB>text<TAB>message<TAB>line`). Each line of the file is a text.

use harper_plugin_api::{LanguagePlugin, LintRequest};
use harper_pt::plugin::Portuguese;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dialect, path] = &args[..] else {
        panic!("usage: lint_text pt-BR|pt-PT FILE")
    };
    let text = std::fs::read_to_string(path).unwrap();
    let mut plugin = Portuguese::new();
    for line in text.lines() {
        let chars: Vec<char> = line.chars().collect();
        let mut request = LintRequest::plain(line);
        request.dialect = Some(dialect.clone());
        for lint in plugin.lint(request) {
            let found: String = chars[lint.span.0..lint.span.1].iter().collect();
            println!("{}\t{found}\t{}\t{line}", lint.rule, lint.message);
        }
    }
}
