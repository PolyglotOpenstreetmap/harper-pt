//! Loads the built `harper_pt.wasm` through `harper-plugin-host`, the way `harper-ls` does.
//! After `plugin/tests/plugin_host.rs` of sk-spell/harper-sk (Apache-2.0).
//!
//! Build it first: `just build-wasm`. Without the module these tests do nothing locally and
//! fail in CI, where it must exist.

use std::path::PathBuf;
use std::time::Instant;

use harper_plugin_api::{LintRequest, PluginLint, PluginSuggestion, Region};
use harper_plugin_host::{LoadedPlugin, PluginHost};

fn wasm_path() -> PathBuf {
    std::env::var_os("HARPER_PT_WASM")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("target/wasm32-unknown-unknown/release/harper_pt.wasm")
        })
}

fn load() -> Option<LoadedPlugin> {
    let path = wasm_path();
    if !path.exists() {
        assert!(
            std::env::var_os("CI").is_none(),
            "{} must exist in CI",
            path.display()
        );
        eprintln!(
            "skipping: {} does not exist (run `just build-wasm`)",
            path.display()
        );
        return None;
    }

    let host = PluginHost::new().unwrap();
    let cache = std::env::temp_dir().join("harper-pt-test-cache");
    let t = Instant::now();
    let plugin = host.load_file_cached(&path, &cache).unwrap();
    eprintln!("load (compile + instantiate): {:?}", t.elapsed());
    Some(plugin)
}

fn lint(plugin: &LoadedPlugin, dialect: &str, text: &str) -> Vec<PluginLint> {
    let mut request = LintRequest::plain(text);
    request.dialect = Some(dialect.into());
    plugin.lint(&request).unwrap()
}

fn first_replacement(lint: &PluginLint) -> Option<&str> {
    lint.suggestions.iter().find_map(|s| match s {
        PluginSuggestion::ReplaceWith(w) => Some(w.as_str()),
        _ => None,
    })
}

#[test]
fn reports_what_it_is() {
    let Some(plugin) = load() else { return };
    let info = plugin.info();
    assert_eq!(info.id, "pt");
    assert_eq!(info.name, "Português");
    assert_eq!(info.abi, 1);
    assert_eq!(info.default_dialect.as_deref(), Some("Brazilian"));
    let descriptions = plugin.lint_descriptions().unwrap();
    let config = plugin.default_config().unwrap();
    for rule in ["PortugueseSpellCheck", "PortugueseCrase", "AFimDe"] {
        assert!(descriptions.contains_key(rule), "{rule}");
        assert!(config.contains_key(rule), "{rule}");
    }
}

#[test]
fn finds_a_misspelling_and_suggests_the_fix() {
    let Some(plugin) = load() else { return };
    let t = Instant::now();
    let lints = lint(&plugin, "pt-BR", "Isto foi uma excessão.");
    eprintln!("first lint: {:?}", t.elapsed());

    let spell = lints
        .iter()
        .find(|l| l.rule == "PortugueseSpellCheck")
        .expect("a spelling lint");
    assert_eq!(spell.span, (13, 21));
    assert_eq!(first_replacement(spell), Some("exceção"), "{spell:?}");

    let t = Instant::now();
    lint(&plugin, "pt-BR", "Mais uma frase sem erro.");
    eprintln!("second lint: {:?}", t.elapsed());
}

#[test]
fn each_country_has_its_own_spelling() {
    let Some(plugin) = load() else { return };
    let brazil = "O Antônio tem um problema econômico: não há como fazê-lo dormir.";
    let portugal = "O António tem um problema económico: não há como fazê-lo dormir.";
    for (dialect, own, other) in [("pt-BR", brazil, portugal), ("pt-PT", portugal, brazil)] {
        let lints = lint(&plugin, dialect, own);
        assert!(lints.is_empty(), "{dialect}: {lints:?}");
        let t = Instant::now();
        assert_eq!(lint(&plugin, dialect, other).len(), 2, "{dialect}");
        eprintln!("two misspellings: {:?}", t.elapsed());
    }
    // Without a dialect the text is Brazilian.
    assert!(plugin.lint(&LintRequest::plain(brazil)).unwrap().is_empty());
}

#[test]
fn grammar_rules_run() {
    let Some(plugin) = load() else { return };
    for (text, rule) in [
        ("À partir de amanhã fecha cedo.", "PortugueseCrase"),
        ("A gente vamos à praia.", "PortugueseSubjectVerb"),
        ("Saiu afim de chegar a tempo.", "AFimDe"),
    ] {
        let lints = lint(&plugin, "pt-BR", text);
        assert!(lints.iter().any(|l| l.rule == rule), "{text}: {lints:?}");
    }
}

#[test]
fn regions_report_spans_in_the_whole_text() {
    let Some(plugin) = load() else { return };
    let text = "```\ncode\n```\nUma excessão.";
    let start = text.chars().position(|c| c == 'U').unwrap();
    let mut request = LintRequest::plain(text);
    request.regions = Some(vec![Region {
        start,
        end: text.chars().count(),
        format: "plain".into(),
    }]);
    let lints = plugin.lint(&request).unwrap();
    let spell = lints
        .iter()
        .find(|l| l.rule == "PortugueseSpellCheck")
        .expect("a spelling lint");
    assert_eq!(spell.span, (start + 4, start + 12));
}

#[test]
fn detects_portuguese_and_not_its_neighbours() {
    let Some(plugin) = load() else { return };
    let portuguese = plugin
        .detect("Não é verdade que nós temos sempre razão, mas acontece muitas vezes.")
        .unwrap();
    assert!(portuguese.is_some_and(|c| c > 0.5), "{portuguese:?}");
    for other in [
        "I am happy in the house. You are tired at school. He is at work.",
        "No es verdad que siempre tengamos razón, pero ocurre muchas veces.",
        "Non é verdade que sempre teñamos razón, pero ocorre moitas veces.",
        "Non è vero che abbiamo sempre ragione, ma succede spesso.",
    ] {
        assert_eq!(plugin.detect(other).unwrap(), None, "{other}");
    }
}
