# harper-pt.wasm: Portuguese for Harper as a language plugin

One WebAssembly file that Harper's language plugin host loads (`harper-ls`, `harper-cli`). The
plugin system is Dronakurl's (Dronakurl/harper#14, branch `feature/language-plugins`); this crate
follows [harper-sk](https://github.com/sk-spell/harper-sk) and
[harper-german](https://github.com/Dronakurl/harper-german).

## What it does

- Two dialects, `Brazilian` (`pt-BR`, the default) and `European` (`pt-PT`). The dialect comes with
  each request, like the text.
- `PortugueseSpellCheck` flags words the dictionary of the dialect does not have, and says so when
  the other one does. It judges a verb with its pronouns as one word (*fazer-lo* → *fazê-lo*) and
  knows hyphens, elisions (*d'água*), sentence capitals and abbreviations. Suggestions use the
  replacement table of the dictionary and put common words first.
- `PortugueseCrase`: *à partir de*, *à ele*, *à pé*, *cara à cara*. A missing accent is not
  reported, because it depends on the meaning.
- `PortugueseContraction`: *em o*, *de ele*, *por a*, but not before an infinitive (*apesar de ele
  ter vindo*).
- `PortugueseSubjectVerb`: *a gente vamos*, *nós vai*. `PortugueseMimInfinitive`: *para mim
  fazer*. `PortugueseParticiple`: *tinha chego*.
- `PortugueseExistentialHaver`: *houveram problemas*, *podem haver*. `PortugueseTimeElapsed`:
  *fazem dois anos que*. `PortugueseTimeAgo`: *a dois anos atrás*. `PortugueseRedundantAgo`: *há
  dois anos atrás*.
- `PortuguesePorque`, `PortugueseMalMau`, `PortugueseMasMais`, `PortugueseMeia`: words that sound
  alike. Only *porque* depends on the dialect: Brazil asks *Por que você saiu?*, Portugal *Porque
  saíste?*
- `PortugueseMonth`, `PortugueseSpacing`, `PortugueseNumberUnit`, `PortugueseRepeatedWord`,
  `PortugueseSentenceStart`.
- Eleven Weir rules for fixed expressions, in `src/linting/weir_rules/`.
- Messages in Portuguese and English (a Weir rule has `messagePt` next to `message`). They are
  Portuguese until the host names another interface language.
- Language detection, which leaves Galician, Spanish, Italian, French and English alone.

Not in the rules, because they are disputed or right in some sense: *de encontro a*, *ao invés de*,
*seje*.

A new rule goes in `src/linting/`, in `RULE_GROUPS` and in `RULE_LABELS`; a test fails if one is
missing. A rule that looks at a few words in a row is a function in `RUN_RULES`.

## How careful the rules are

The rules were tried on 16,634 sentences: the UD Portuguese GSD treebank (9,616, Brazilian) checked
as Brazilian and Bosque (7,018, newspapers of both countries, partly from before the spelling
agreement) checked as European. The texts are not included here. The false alarms seen there were
fixed.

The grammar and typography rules still report 126 things there, and all were read. All are mistakes
in the text or in how the treebank was made: 53 missing or extra spaces next to punctuation, 47 months with a
capital in a date (correct in Portugal before the agreement), 18 units without a space, and only 8
of the other kinds (*à proteger*, *podem haver*, *ao meu ver*, *afim de*). So most rules were hardly
exercised: that they are quiet on edited text is known, how they do on careless text is not. Nor
does it say how many mistakes they miss: the rules cover a few common ones.

The spell check flags 7,058 words in GSD and 6,795 in Bosque. Of these, hunspell accepts only
*IPHONE* and 17 with a hyphen (*auto-estrada*, *vende-las*). 87 % (GSD) and 71 % (Bosque) are
capitalised, mostly names; many of the rest are foreign words, spellings from before the agreement
and, in Bosque, Brazilian words that Portugal does not have.

Language detection was tried on single sentences of ten words or more, 5,000 of each corpus. It
recognises 93 % (GSD) and 94 % (Bosque) of the Portuguese ones and mistakes 2 Spanish, 1
Italian, 3 French and no Dutch ones for Portuguese. There was no Galician corpus: the tests have
four Galician sentences, and more will be mistaken.

## Building

```bash
just check         # formatting and clippy
just test          # native tests
just test-plugin   # build the module, load it through harper-plugin-host
just lint-text pt-BR FILE
just release-files # dist/harper-pt.wasm and its sha256
```

`build.rs` expands the two word lists into `lexicon.fst`, one automaton with the forms of both
dialects, their dialect, and whether they are infinitives. The module searches the
automaton in place, so nothing is unpacked when it loads.

Measured on 26 December 2026 with `harper-plugin-host`: the module is 9.6 MB (5.1 MB compressed).
The first load compiles it in about 3 s; loading it from the cache after that takes 10 ms, the first
check 5 ms and a short sentence after that 0.1 ms. An unknown word takes 2 to 6 ms the first time,
for the suggestions, and nothing after that: they are remembered.

To release: set `version` in `Cargo.toml`, then push a tag `plugin-v` + that version or publish a
release with that tag on GitHub. The release workflow adds the files.

## Known differences from hunspell

- Words VERO marks with WARN (*criticos*, *pára*) are errors.
- A chain joined by hyphens is accepted if its parts are right (*político-cultural*), in both
  dialects. hunspell does this only for Portugal.
- A prefix that the spelling agreement joins (*auto-estrada*) is an error if the dictionary has the
  joined word (*autoestrada*).
- *Encontramo-nos* is right and *encontramos-nos*, *encontra-lo* are not.
