//! Words that sound alike, in phrases where only one of them is right.
//!
//! - `PortugueseMalMau`: *mal* is the adverb (opposite *bem*), *mau* the adjective (*bom*);
//! - `PortugueseMasMais`: *mas* is *but*, *mais* is *more*;
//! - `PortugueseMeia`: *meio cansada*: *meio* as an adverb does not change;
//! - `PortugueseParticiple`: *tinha chego* for *tinha chegado*.

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run};

/// (what is wrong, what is right).
const MAL_MAU: &[(&str, &str)] = &[
    ("mal humor", "mau humor"),
    ("mal cheiro", "mau cheiro"),
    ("mal hálito", "mau hálito"),
    ("mal estado", "mau estado"),
    ("mal exemplo", "mau exemplo"),
    ("mal funcionamento", "mau funcionamento"),
    ("mal desempenho", "mau desempenho"),
    ("mal comportamento", "mau comportamento"),
    ("mau educado", "mal-educado"),
    ("mau educada", "mal-educada"),
    ("mau humorado", "mal-humorado"),
    ("mau humorada", "mal-humorada"),
    ("mau feito", "malfeito"),
    ("mau feita", "malfeita"),
    ("mau intencionado", "mal-intencionado"),
    ("mau entendido", "mal-entendido"),
    ("mau sucedido", "malsucedido"),
    ("mau sucedida", "malsucedida"),
    ("mau pago", "mal pago"),
];

pub fn check_mal(context: Context, run: &Run) -> Vec<Lint> {
    (0..run.words.len())
        .filter_map(|at| {
            let (_, right) = MAL_MAU.iter().find(|(wrong, _)| run.reads(at, wrong))?;
            let why = context.say(
                (
                    "‘Mal’ é o contrário de ‘bem’, ‘mau’ o contrário de ‘bom’",
                    "“Mal” is the opposite of “bem”, “mau” of “bom”",
                ),
                right,
            );
            Some(run.fix(at, 2, right, LintKind::WordChoice, why))
        })
        .collect()
}

pub fn check_mas(context: Context, run: &Run) -> Vec<Lint> {
    (0..run.words.len())
        .filter_map(|at| {
            let (previous, next) = (run.text_before(at), run.text(at + 1));
            let ends = at + 1 == run.words.len();
            let right = match run.text(at) {
                "mas" if next == "ou" && run.text(at + 2) == "menos" => "mais",
                "mas" if at > 1 && previous == "vez" && run.text(at - 2) == "cada" => "mais",
                "mas" if at > 0 && next == "do" && run.text(at + 2) == "que" => "mais",
                "mas" if ends && matches!(previous, "nunca" | "muito" | "pouco") => "mais",
                // `Não só canta, mais também dança`.
                "mais" if at == 0 && run.before == Some(',') && next == "também" => "mas",
                _ => return None,
            };
            let why = context.say(
                (
                    "‘Mas’ opõe, ‘mais’ soma",
                    "“Mas” means but, “mais” means more",
                ),
                right,
            );
            Some(run.fix(at, 1, right, LintKind::WordChoice, why))
        })
        .collect()
}

const TO_BE: &[&str] = &[
    "é", "sou", "era", "está", "estou", "estava", "esteve", "fica", "fiquei", "ficou", "anda",
    "ando", "andava", "parece", "parecia", "tá", "tô", "sinto-me", "me",
];

/// What people are half of. Nouns are left out: *meia louca* is, *meia amiga* is not here.
const FEMININE: &[&str] = &[
    "cansada",
    "triste",
    "doente",
    "confusa",
    "perdida",
    "tonta",
    "nervosa",
    "estranha",
    "louca",
    "chateada",
    "preocupada",
    "aborrecida",
    "assustada",
    "desconfiada",
    "atrasada",
    "bêbada",
    "deprimida",
    "irritada",
    "morta",
    "tímida",
];

pub fn check_meia(context: Context, run: &Run) -> Vec<Lint> {
    (1..run.words.len())
        .filter(|&at| {
            run.text(at) == "meia"
                && TO_BE.contains(&run.text(at - 1))
                && FEMININE.contains(&run.text(at + 1))
        })
        .map(|at| {
            let why = context.say(
                (
                    "No sentido de ‘um pouco’, ‘meio’ não varia",
                    "In the sense of “a bit”, “meio” does not change",
                ),
                "meio",
            );
            run.fix(at, 1, "meio", LintKind::Agreement, why)
        })
        .collect()
}

/// Not *tem*: in *tem trago* and *tem falo* the second word is a noun.
const HAVING: &[&str] = &[
    "tinha",
    "tinham",
    "tivesse",
    "tivessem",
    "terá",
    "teria",
    "teriam",
    "ter",
    "havia",
    "haviam",
    "tínhamos",
];

const PARTICIPLES: &[(&str, &str)] = &[
    ("chego", "chegado"),
    ("trago", "trazido"),
    ("compro", "comprado"),
    ("perco", "perdido"),
    ("falo", "falado"),
    ("mando", "mandado"),
];

pub fn check_participle(context: Context, run: &Run) -> Vec<Lint> {
    (1..run.words.len())
        .filter_map(|at| {
            let before = at - usize::from(matches!(run.text(at - 1), "já" | "nem") && at > 1);
            let (_, right) = PARTICIPLES.iter().find(|p| p.0 == run.text(at))?;
            HAVING.contains(&run.text_before(before)).then(|| {
                let why = context.say(
                    (
                        "Este verbo só tem o particípio regular",
                        "This verb has the regular participle only",
                    ),
                    right,
                );
                run.fix(at, 1, right, LintKind::Grammar, why)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn mal_and_mau() {
        let rule = "PortugueseMalMau";
        assert_fix(rule, "Está de mal humor.", "Está de mau humor.");
        assert_fix(rule, "Foi um mau entendido.", "Foi um mal-entendido.");
        assert_clean(rule, "Dormiu mal, é mau aluno e está de mau humor.");
    }

    #[test]
    fn mas_and_mais() {
        let rule = "PortugueseMasMais";
        for (wrong, right) in [
            ("Está mas ou menos.", "Está mais ou menos."),
            ("Fica cada vez mas caro.", "Fica cada vez mais caro."),
            ("Ganha mas do que eu.", "Ganha mais do que eu."),
            (
                "Não só canta, mais também dança.",
                "Não só canta, mas também dança.",
            ),
        ] {
            assert_fix(rule, wrong, right);
        }
        for text in [
            "Quero, mas não posso.",
            "Mas do que falas?",
            "Tentou muito, mas pouco conseguiu.",
            "Quero mais um.",
        ] {
            assert_clean(rule, text);
        }
    }

    #[test]
    fn meia() {
        let rule = "PortugueseMeia";
        assert_fix(rule, "Ela está meia cansada.", "Ela está meio cansada.");
        for text in [
            "É meia hora.",
            "Está meio cansada.",
            "Comprou uma meia estranha.",
        ] {
            assert_clean(rule, text);
        }
    }

    #[test]
    fn participles() {
        let rule = "PortugueseParticiple";
        assert_fix(rule, "Ele tinha chego cedo.", "Ele tinha chegado cedo.");
        assert_fix(
            rule,
            "Se já tivesse trago o bolo.",
            "Se já tivesse trazido o bolo.",
        );
        assert_clean(rule, "Eu chego cedo. Tem trago para beber?");
    }
}
