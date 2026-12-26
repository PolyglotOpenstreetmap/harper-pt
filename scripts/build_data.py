#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# After scripts/build_data.py of harper-nl and the generators of sk-spell/harper-sk
# (copyright 2026 Branislav Klocok).
#
# The generated data are derived from two hunspell dictionaries and stay under their licence,
# see NOTICE.
"""build_data.py — translate the two Portuguese hunspell dictionaries for harper-pt.

For each dialect, in data/pt-BR and data/pt-PT:

    dictionary.dict   the word list, one entry per line with its affix flags
    annotations.json  the affix classes, suggestion hints and hyphen patterns
    nosuggest.txt     words that are right but never suggested
    forbidden.txt     words that are wrong even where an affix makes them (*mena* + *s*)

and for both together:

    data/infinitives.txt  infinitives that cannot be a feminine noun or an adjective, which some
                          grammar rules need (*à fazer*, but not *à colher*)

The word lists are in Harper's own format. Expanded they are 10.5 million forms for Brazil, most
of them verbs with a pronoun (*dar-lhe-ia*), so nothing here writes them out: plugin/build.rs
expands them into one compact automaton.

Usage: build_data.py --br DICTIONARIES/pt_BR/pt_BR --pt DICTIONARIES/pt_PT/pt_PT -o data
"""
import argparse
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import hunspell_pt as hunspell  # noqa: E402

SOURCES = {
    "pt-BR": [
        "Brazilian Portuguese dictionary data for Harper.",
        "Derived from VERO, Verificador Ortográfico Livre, as distributed in",
        "LibreOffice/dictionaries <https://github.com/LibreOffice/dictionaries> (pt_BR).",
        "Copyright (C) 2006 - 2013 Raimundo Santos Moura.",
    ],
    "pt-PT": [
        "European Portuguese dictionary data for Harper.",
        "Derived from the dictionary of Projecto Natura, Universidade do Minho, as distributed in",
        "LibreOffice/dictionaries <https://github.com/LibreOffice/dictionaries> (pt_PT).",
        "Copyright (C) 2006 - 2012 José João de Almeida, Rui Vilela, Alberto Simões.",
    ],
}
LICENCE = [
    "SPDX-License-Identifier: MPL-1.1 (full text: LICENSE-MPL-1.1; see NOTICE)",
    "GENERATED FILE, do not edit by hand. Rebuild with scripts/build_data.py.",
]

# The affix classes of VERO that conjugate a verb.
BRAZILIAN_VERB = set("aeochrsinqdmkp")
# Feminine nouns VERO does not tell from verbs and Natura does not list as nouns.
NOT_ONLY_VERBS = {"colher", "mulher"}


def standalone(word):
    """Can the word list hold `word`? Phrases, and what is no word at all, are left out."""
    return any(c.isalpha() for c in word) and not any(c in word for c in " /#")


def build(entries, affixes, special):
    """(lines of the word list, words never suggested, words that are always wrong)."""
    bad = {special[k] for k in ("FORBIDDENWORD", "WARN") if k in special}
    never = special.get("NOSUGGEST")
    # WARN marks "rare or misspelled" words (*criticos*). hunspell accepts them with a warning,
    # which nobody sees; they are misspellings, so they are left out.
    forbidden = {e.word for e in entries if e.flags & bad}
    lines, nosuggest = {}, set()
    for entry in entries:
        if entry.word in forbidden or not standalone(entry.word):
            continue
        flags = "".join(sorted(entry.flags & affixes.keys()))
        lines[f"{entry.word}/{flags}" if flags else entry.word] = None
        if never in entry.flags:
            nosuggest.add(entry.word)
        # Harper's format cannot say that an affixed form takes affixes of its own.
        for form, cont in hunspell.chained(entry, affixes):
            further = "".join(sorted(cont & affixes.keys()))
            if further and form not in forbidden:
                lines[f"{form}/{further}"] = None
            if never in cont:
                nosuggest.add(form)
    return list(lines), nosuggest, forbidden


def infinitives(brazilian, european):
    """Infinitives with no feminine or adjective reading."""
    verbs = {e.word for e in brazilian if e.flags & BRAZILIAN_VERB}
    others = set(NOT_ONLY_VERBS)
    for e in european:
        category = re.search(r"CAT=(\w+)", e.tags)
        category = category.group(1) if category else ""
        if category == "v":
            verbs.add(e.word)
        elif category in ("adj", "a_nc") or (category == "nc" and "G=m" not in e.tags):
            others.add(e.word)
    return sorted(w for w in verbs - others if re.fullmatch(r"\w+([aei]r|[pô]or|ôr|ir)|ir", w))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--br", required=True, help="pt_BR without .aff/.dic")
    ap.add_argument("--pt", required=True, help="pt_PT without .aff/.dic")
    ap.add_argument("-o", "--out", default="data")
    ap.add_argument("--source-rev", default="unknown")
    a = ap.parse_args()

    read = {}
    for dialect, base in (("pt-BR", a.br), ("pt-PT", a.pt)):
        affixes, hints, breaks, special = hunspell.read_aff(base + ".aff")
        entries = read[dialect] = list(hunspell.read_dic(base + ".dic"))
        header = SOURCES[dialect] + LICENCE + [f"Source revision: {a.source_rev}"]
        comment = "".join(f"# {line}\n" for line in header)
        out = os.path.join(a.out, dialect)
        os.makedirs(out, exist_ok=True)

        lines, nosuggest, forbidden = build(entries, affixes, special)
        with open(os.path.join(out, "dictionary.dict"), "w", encoding="utf-8") as f:
            f.write(f"{len(lines)}\n{comment}" + "\n".join(lines) + "\n")
        for name, words in (("nosuggest.txt", nosuggest), ("forbidden.txt", forbidden)):
            with open(os.path.join(out, name), "w", encoding="utf-8") as f:
                f.write(comment + "".join(f"{w}\n" for w in sorted(words)))
        with open(os.path.join(out, "annotations.json"), "w", encoding="utf-8") as f:
            f.write(annotations(header, affixes, hints, breaks))
        print(f"{dialect}: {len(lines):,} entries, {len(affixes)} affix classes", file=sys.stderr)

    words = infinitives(read["pt-BR"], read["pt-PT"])
    with open(os.path.join(a.out, "infinitives.txt"), "w", encoding="utf-8") as f:
        f.write("# Infinitives of both dictionaries that are no feminine noun and no adjective.\n")
        f.write("".join(f"# {line}\n" for d in SOURCES.values() for line in d))
        f.write("".join(f"# {line}\n" for line in LICENCE + [f"Source revision: {a.source_rev}"]))
        f.write("".join(f"{w}\n" for w in words))
    print(f"infinitives: {len(words):,}", file=sys.stderr)


def annotations(header, affixes, hints, breaks):
    """Harper's annotations.json, with one affix rule per line to keep it reviewable."""
    def dump(value):
        return json.dumps(value, ensure_ascii=False)

    classes = []
    for flag, affix in affixes.items():
        rules = ",\n".join("   " + dump({"remove": r.remove, "add": r.add,
                                         "condition": r.condition}) for r in affix.rules)
        classes.append(f'  {dump(flag)}: {{"kind": {dump(affix.kind)}, '
                       f'"cross_product": {dump(affix.cross)}, "target": [], '
                       f'"base_metadata": {{}}, "replacements": [\n{rules}\n  ]}}')
    return (f'{{\n "#": {dump(header)},\n "affixes": {{\n' + ",\n".join(classes) + "\n },\n"
            f' "properties": {{}},\n "suggestions": {dump(hints)},\n'
            f' "breaks": {dump(breaks)}\n}}\n')


if __name__ == "__main__":
    main()
