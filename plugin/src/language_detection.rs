//! Is a text Portuguese?
//!
//! Portuguese has few spellings of its own (*ã*, *õ*, *lh*, *nh*) and shares many small words with Spanish,
//! Italian, French and above all Galician, so this counts common words: those only Portuguese has
//! count for it, those only a neighbour has count against it. No dictionary is needed: a host can
//! ask before the plugin loads.

use harper_core::parsers::Parser;

use crate::parsers::PlainPortuguese;

/// Common words of Portuguese and of none of its neighbours.
const PORTUGUESE: &[&str] = &[
    "não", "uma", "umas", "são", "você", "vocês", "em", "isso", "isto", "também", "então", "até",
    "mais", "muito", "muita", "muitos", "minha", "sua", "tem", "têm", "há", "foram", "às", "pelo",
    "pela", "pelos", "pelas", "num", "numa", "dum", "duma", "nós", "ela", "elas", "ainda", "já",
    "está", "depois", "bem", "bom", "seus", "suas", "seu", "meu", "quem", "nem", "eles", "ele",
    "dele", "dela", "estão", "ser", "fazer", "agora", "tudo", "sempre", "sem", "quando", "ou",
    "só", "porque", "nosso", "nossa", "um", "assim", "aqui", "onde",
];

/// Common words Galician has as well: they tell Portuguese from the others only.
const WITH_GALICIAN: &[&str] = &[
    "o", "os", "do", "dos", "da", "das", "no", "nos", "na", "nas", "ao", "aos", "e", "foi", "eu",
    "com", "à", "é",
];

/// Words that a neighbour has and Portuguese does not.
const FOREIGN: &[&[&str]] = &[
    // Spanish
    &[
        "el", "los", "las", "una", "unos", "unas", "y", "en", "con", "del", "al", "pero", "más",
        "muy", "es", "lo", "su", "sus", "fue", "hay", "yo", "ella", "hasta", "también", "bien",
    ],
    // Galician
    &[
        "unha", "unhas", "non", "polo", "pola", "polos", "polas", "co", "coa", "cos", "coas",
        "tamén", "ata", "máis", "moi", "moito", "ten", "teñen", "dunha", "nunha", "dun", "nun",
        "xa", "despois", "foron", "cando", "mellor", "sen", "ese", "iso", "hai", "son", "estivo",
    ],
    // Italian
    &[
        "il", "gli", "di", "che", "è", "per", "sono", "della", "delle", "dei", "nel", "nella",
        "alla", "ma", "anche", "ho", "ha", "ed",
    ],
    // French
    &[
        "le", "les", "des", "du", "et", "est", "une", "un", "dans", "pour", "pas", "qui", "nous",
        "vous", "il", "elle", "sur", "ce", "au",
    ],
    // Dutch and German
    &[
        "het", "een", "van", "voor", "op", "zijn", "werd", "und", "der", "die", "ist", "nicht",
    ],
    // English
    &[
        "the", "and", "to", "of", "in", "is", "that", "for", "with", "you", "it", "was", "are",
    ],
];

/// How sure we are that `text` is Portuguese, from 0 to 1, or `None` if it does not look it or is
/// too short to say. `english_ratio` is the share of its words in Harper's English dictionary, if
/// the host knows it.
pub fn portuguese_confidence(text: &str, english_ratio: Option<f32>) -> Option<f32> {
    let chars: Vec<char> = text.chars().collect();
    let words: Vec<String> = PlainPortuguese
        .parse(&chars)
        .iter()
        .filter(|t| t.kind.is_word())
        .map(|t| t.get_ch(&chars).iter().collect::<String>().to_lowercase())
        .collect();
    if words.len() < 4 {
        return None;
    }
    let share = |test: &dyn Fn(&str) -> bool| {
        words.iter().filter(|w| test(w)).count() as f32 / words.len() as f32
    };
    // *Nação*, *corações*, *trabalho*, *minha*: no neighbour writes these.
    let typical = |w: &str| w.contains(['ã', 'õ']) || w.contains("lh") || w.contains("nh");
    let own = share(&|w| PORTUGUESE.contains(&w) || typical(w));
    let shared = share(&|w| WITH_GALICIAN.contains(&w));
    let foreign = share(&|w| FOREIGN.iter().any(|words| words.contains(&w)));
    let native = own + shared / 2.0;
    if foreign * 2.0 >= native || english_ratio.is_some_and(|r| r > 0.85) {
        return None;
    }
    match native {
        n if n >= 0.25 && own >= 0.08 => Some(0.93),
        n if n >= 0.15 && own > 0.0 => Some(0.85),
        n if n >= 0.08 && own > 0.0 && foreign == 0.0 => Some(0.6),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::portuguese_confidence;

    fn confidence(text: &str) -> Option<f32> {
        portuguese_confidence(text, None)
    }

    #[test]
    fn recognizes_portuguese() {
        for text in [
            "Hoje o tempo está bom e eu vou à praia.",
            "A câmara decidiu que a ponte não será substituída este ano.",
            "Você pode me ligar amanhã sobre a reunião?",
            "Não sabemos onde ele ficou, mas havemos de o encontrar.",
        ] {
            assert!(confidence(text).is_some_and(|c| c >= 0.6), "{text}");
        }
    }

    #[test]
    fn leaves_the_neighbours_alone() {
        for text in [
            // Spanish
            "La casa está en el centro de la ciudad y tiene un jardín muy bonito.",
            "No sé dónde se quedó, pero lo vamos a encontrar.",
            "Este es el libro que me gusta más de todos.",
            // Galician
            "Non sabemos onde quedou, pero imos atopalo.",
            "A casa está no centro da cidade e ten un xardín moi bonito.",
            "O goberno decidiu que a ponte será substituída o ano que vén por unha nova.",
            // Italian
            "La casa è nel centro della città e ha un bel giardino.",
            "Non so dove sia rimasto, ma lo troveremo.",
            // French
            "Le chien est allé dans la campagne avec son maître et il a mangé.",
            "La maison est au centre de la ville et elle a un beau jardin.",
            // English, Dutch
            "The house is in the middle of our street and we have a garden.",
            "Het huis staat in het midden van de straat en heeft een tuin.",
        ] {
            assert_eq!(confidence(text), None, "{text}");
        }
    }

    #[test]
    fn says_nothing_about_a_few_words() {
        assert_eq!(confidence("A casa"), None);
        assert_eq!(confidence(""), None);
    }
}
