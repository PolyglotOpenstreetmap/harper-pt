//! Portuguese for Harper, built as a WebAssembly language plugin.
//!
//! The words come from the hunspell dictionaries of VERO (Brazil) and Projecto Natura (Portugal)
//! through the generator in this repository (`../scripts/`, `../data/`). The structure follows
//! sk-spell/harper-sk and Dronakurl/harper-german.

pub mod language_detection;
pub mod linting;
pub mod messages;
pub mod parsers;
pub mod plugin;
pub mod spell;

#[cfg(target_arch = "wasm32")]
mod wasm_support;
