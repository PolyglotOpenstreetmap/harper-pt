# harper-pt

Portuguese for [Harper](https://github.com/Automattic/harper), the offline grammar and spell
checker: a language plugin, `harper-pt.wasm`, and the data it is built from. It has the spelling
of Brazil and that of Portugal; **Brazilian is the default.**

**The dictionaries are the work of others**: [VERO](http://pt-br.libreoffice.org/projetos/projeto-vero-verificador-ortografico/) by
Raimundo Santos Moura and contributors for Brazil, and that of
[Projecto Natura](http://natura.di.uminho.pt) at the Universidade do Minho for Portugal. This
repository translates the copies in
[LibreOffice/dictionaries](https://github.com/LibreOffice/dictionaries) into files the plugin can
read, and keeps that translation re-runnable. It follows
[sk-spell/harper-sk](https://github.com/sk-spell/harper-sk), which does this for Slovak, and
harper-nl, its Dutch counterpart. It is unofficial: none of these projects, nor Harper, has
reviewed it.

Guia em português: [docs/guia.pt.md](docs/guia.pt.md).

## Using it

The module needs a Harper with the language plugin host, which official Harper does not have
yet. `harper-ls` and `harper-cli` with the host come without a language, so the builds in the
`tools-v…` [releases of harper-sk](https://github.com/sk-spell/harper-sk/releases) (Linux and
Windows) work for Portuguese as well. Or build them from the
[`feature/language-plugins`](https://github.com/Dronakurl/harper/tree/feature/language-plugins)
branch.

```sh
harper-cli plugin install harper-pt.wasm
harper-cli lint --language pt texto.txt      # Brazil
harper-cli lint --language pt-PT texto.txt   # Portugal
```

`harper-ls` recognises Portuguese documents of ten words or more; set `fallbackLanguage` to `"pt"`
for shorter ones. It does not find out which country a text is from: set `dialect` to `"pt-PT"`
for European Portuguese.

Unlike harper-sk, this repository does not build browser and Thunderbird add-ons or the tools
themselves.

## What is in here

| Path | What it is |
|---|---|
| `data/pt-BR/` | Brazil: 312,232 entries, expanding to 10.5 million word forms |
| `data/pt-PT/` | Portugal: 42,976 entries, 1.06 million word forms |
| `…/dictionary.dict` | the word list, each word with its affix classes |
| `…/annotations.json` | affix classes, suggestion hints (REP, MAP, KEY, TRY), hyphen patterns (BREAK) |
| `…/forbidden.txt`, `nosuggest.txt` | words that are always wrong; words never suggested |
| `data/infinitives.txt` | infinitives that are nothing else, for the grammar rules |
| `data/frequency/classes.tsv` | how common a word is, to order suggestions ([more](data/frequency/README.md)) |
| `plugin/` | the plugin: spell check, grammar rules, language detection ([more](plugin/README.md)) |
| `scripts/build_data.py`, `hunspell_pt.py` | the hunspell files → `data/` |
| `scripts/check_data.py`, `forms.py`, `expand.py` | the checks against hunspell |

Everything in `data/` is generated. Do not edit it by hand: fix the generator, or report the word
to the dictionary it comes from.

## Rebuilding

```sh
make                 # clone or update the two dictionaries, then regenerate data/
make build UPSTREAM=../dictionaries
make check           # unit tests and the checks against hunspell (needs hunspell and Rust)
```

The scripts need Python 3 and git, no packages. The files name the revision they came from. A
workflow rebuilds them every Monday and opens a pull request if they changed.

## How Portuguese differs from Slovak and Dutch here

**Two spellings in one module.** *Econômico*, *bebê* and *Antônio* are right in Brazil,
*económico*, *bebé* and *António* in Portugal. Each dialect is checked with its own dictionary. A
word that only the other one has is reported as such.

**Verbs with pronouns.** *Dar-lhe-ia* and *fazê-lo* are single words to a spell checker, and VERO
lists every combination: 7.8 of its 10.5 million forms have a hyphen. harper-sk trims its list to
fit in memory. Here nothing is trimmed: `plugin/build.rs` puts the forms of both dialects into one
automaton (an FST) of 3.9 MB, which is part of the module and read where it lies.

**The spelling agreement of 1990.** Both dictionaries follow it, so *acção* and *idéia* are
reported. Where the two countries differ, or allow two forms, what the dictionary has is what
counts. Projecto Natura, for example, has *respetivo* and *perspetiva* only.

## How faithful is it

hunspell with the source files is the judge, for each dialect with its own. Both checks run in CI.

| Check | Question | Brazil | Portugal |
|---|---|---|---|
| precision | is every form we generate a word hunspell accepts? | 1,915 are not, 0.018 % | 6 are not, 0.001 % |
| coverage | of the 200,000 most common words in subtitles, which do we judge differently? hunspell accepts, we reject: | 3 words, 0.003 % of the text | 638 words, 0.014 % of the text |
| | hunspell rejects, we accept: | 0 | 652 words, 0.017 % of the text |

The limits are those of harper-nl: 0.1 % invented, 0.1 % lost, 0.2 % too lax.

- The 1,915 are abbreviations (*Aprox.*), which `hunspell -l` reads without their full stop.
- Lost in Brazil are *pára*, *socio* and *criticos*. VERO marks them as probably wrong (WARN) and
  hunspell then accepts them silently; here they are errors.
- For Portugal, hunspell accepts anything with a hyphen whose parts are words. The plugin does not
  accept *conhece-lo* (for *conhecê-lo*), *vamos-nos* or *auto-estrada* (now *autoestrada*). *Tu
  conhece-lo* is right in theory, but it is almost always the other word that is meant. The plugin
  does accept *encontramo-nos*, which hunspell rejects.
- The Brazilian subtitle list has no words with hyphens, so for Brazil this check says nothing
  about them. The precision check covers the ones in VERO.

## Licensing

Mixed, file by file. [`NOTICE`](NOTICE) has the full statement.

- **`data/`**: MPL 1.1 ([text](LICENSE-MPL-1.1)). Projecto Natura offers GPL 2, LGPL 2.1 or
  MPL 1.1; VERO offers LGPL 3 and MPL, without naming its version.
- **`data/frequency/classes.tsv`**: CC BY-SA 4.0, from the OpenSubtitles frequency lists of
  [hermitdave/FrequencyWords](https://github.com/hermitdave/FrequencyWords)
  ([text](LICENSE-CC-BY-SA-4.0)).
- **Everything else**: Apache-2.0, like Harper ([text](LICENSE-APACHE-2.0)).

`harper-pt.wasm` contains all three.
