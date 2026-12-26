#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""hunspell_pt.py — read the hunspell files of the two Portuguese dictionaries.

VERO (Brazil) and Projecto Natura (Portugal) both use flags of one character. VERO also has
flags on what an affix makes (`Alagoas/Ý`), and BREAK patterns that say which parts may be split
off at a hyphen.
"""
import re
from collections import namedtuple

Rule = namedtuple("Rule", "remove add condition cont")
Affix = namedtuple("Affix", "flag kind cross rules")
Entry = namedtuple("Entry", "word flags tags")


def read_aff(path):
    """(affixes by flag, suggestion hints, BREAK patterns, special flags by keyword)."""
    affixes, breaks, special = {}, [], {}
    hints = {"rep": [], "map": [], "key": [], "try": ""}
    with open(path, encoding="utf-8-sig") as f:
        for line in f:
            parts = line.split()
            if not parts or line.startswith("#"):
                continue
            key = parts[0]
            if key in ("SFX", "PFX"):
                flag = parts[1]
                if flag not in affixes:
                    affixes[flag] = Affix(flag, "suffix" if key == "SFX" else "prefix",
                                          parts[2] == "Y", [])
                    continue
                add, _, cont = parts[3].partition("/")
                affixes[flag].rules.append(Rule(
                    "" if parts[2] == "0" else parts[2],
                    "" if add == "0" else add,
                    parts[4] if len(parts) > 4 else ".",
                    frozenset(cont)))
            elif key == "REP" and len(parts) >= 3:
                hints["rep"].append([parts[1], parts[2]])
            elif key == "MAP" and not parts[1].isdigit():
                hints["map"].append(list(parts[1]))
            elif key == "KEY":
                hints["key"] = [row for row in parts[1].split("|") if row]
            elif key == "TRY":
                hints["try"] = parts[1]
            elif key == "BREAK" and not parts[1].isdigit():
                breaks.append(parts[1])
            elif key in ("FORBIDDENWORD", "NOSUGGEST", "WARN"):
                special[key] = parts[1]
    return affixes, hints, breaks, special


def read_dic(path):
    """Every entry with its flags and the grammatical notes that follow it."""
    with open(path, encoding="utf-8-sig") as f:
        lines = f.read().splitlines()
    for line in lines[1:]:                    # the first line is the entry count
        entry, _, tags = line.partition("\t")
        word, _, flags = entry.strip().partition("/")
        if word:
            yield Entry(word, frozenset(flags.split(" ")[0]), tags.strip())


def matches(rule, kind, word):
    if kind == "suffix":
        return word.endswith(rule.remove) and (
            rule.condition == "." or re.search(f"(?:{rule.condition})$", word) is not None)
    return word.startswith(rule.remove) and (
        rule.condition == "." or re.match(rule.condition, word) is not None)


def apply(rule, kind, word):
    if kind == "suffix":
        return word[:len(word) - len(rule.remove)] + rule.add
    return rule.add + word[len(rule.remove):]


def chained(entry, affixes):
    """(form, flags) of the affixed forms that carry flags of their own."""
    for flag in sorted(entry.flags & affixes.keys()):
        affix = affixes[flag]
        for rule in affix.rules:
            if rule.cont and matches(rule, affix.kind, entry.word):
                yield apply(rule, affix.kind, entry.word), rule.cont
