# SPDX-License-Identifier: Apache-2.0
"""The word forms of one dialect, from its folder in data/."""
import os

from expand import expand_word, load_affixes, parse_word_list


def read_lines(path):
    with open(path, encoding="utf-8") as f:
        return [line for line in f.read().split("\n") if line and not line.startswith("#")]


def forms(folder, wanted=lambda word: True):
    """Every form of the entries whose word is `wanted`; some come more than once. Brazil has over
    ten million, so they are made one by one."""
    affixes, _ = load_affixes(os.path.join(folder, "annotations.json"))
    forbidden = set(read_lines(os.path.join(folder, "forbidden.txt")))
    for word, flags in parse_word_list(os.path.join(folder, "dictionary.dict")):
        if wanted(word):
            yield from (f for f in expand_word(word, flags, affixes) if f not in forbidden)
