#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Tests of the translation from the two hunspell dictionaries, on one of a few words."""
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import build_data  # noqa: E402
import hunspell_pt  # noqa: E402
from forms import forms  # noqa: E402

DATA = os.path.join(HERE, "..", "data")
UPSTREAM = os.path.join(HERE, "..", "upstream", "dictionaries")

AFF = """\
SET UTF-8
FLAG UTF-8
TRY ao
WARN ~
NOSUGGEST Ý
FORBIDDENWORD ý
REP 1
REP ç ss
BREAK 1
BREAK ^ex-
SFX B Y 2
SFX B 0 s [ao]
SFX B r res r
SFX C Y 1
SFX C 0 zinho/B o
PFX A Y 1
PFX A 0 re [^r]
"""


class Reader(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.aff = os.path.join(folder.name, "pt.aff")
        self.dic = os.path.join(folder.name, "pt.dic")
        with open(self.aff, "w", encoding="utf-8-sig") as f:
            f.write(AFF)

    def build(self, dic):
        with open(self.dic, "w", encoding="utf-8") as f:
            f.write(dic)
        affixes, _, _, special = hunspell_pt.read_aff(self.aff)
        return build_data.build(list(hunspell_pt.read_dic(self.dic)), affixes, special)

    def test_hints_and_breaks(self):
        _, hints, breaks, special = hunspell_pt.read_aff(self.aff)
        self.assertEqual(hints["rep"], [["ç", "ss"]])
        self.assertEqual(breaks, ["^ex-"])
        self.assertEqual(special["NOSUGGEST"], "Ý")

    def test_an_affixed_form_with_affixes_is_an_entry_of_its_own(self):
        lines, *_ = self.build("1\ncarro/BC\n")
        self.assertEqual(lines, ["carro/BC", "carrozinho/B"])

    def test_tags_are_not_part_of_the_word(self):
        lines, *_ = self.build("1\ncasa/B\t[CAT=nc,G=f]\n")
        self.assertEqual(lines, ["casa/B"])

    def test_bad_words_are_left_out_and_some_never_suggested(self):
        lines, never, wrong = self.build("4\nmenas/ý\nsocio/~\nputo/ÝB\nbom dia\n")
        self.assertEqual((lines, never, wrong), (["puto/B"], {"puto"}, {"menas", "socio"}))


class CommittedData(unittest.TestCase):
    """The data in the repository hold what the plugin relies on."""

    @staticmethod
    def has(dialect, *words):
        """Which of `words` does the list of `dialect` have? The 10 million forms of Brazil are
        not all made: only those of entries that start with the same letters."""
        starts = tuple(w[:3] for w in words)
        return set(words).intersection(
            forms(os.path.join(DATA, dialect), lambda word: word.startswith(starts)))

    def test_brazil(self):
        words = {"econômico", "ação", "você", "bebê", "dar-lhe-ia", "fazê-lo", "guarda-chuva"}
        self.assertEqual(self.has("pt-BR", *words, "económico", "menas", "criticos"), words)

    def test_portugal(self):
        words = {"económico", "ação", "facto", "bebé", "dar-lhe-ia", "fazê-lo"}
        self.assertEqual(self.has("pt-PT", *words, "econômico", "acção"), words)

    def test_infinitives(self):
        with open(os.path.join(DATA, "infinitives.txt"), encoding="utf-8") as f:
            words = set(f.read().split("\n"))
        self.assertLessEqual({"fazer", "partir", "pôr", "ir", "chover"}, words)
        self.assertFalse({"colher", "mulher", "popular", "casa"} & words)


@unittest.skipUnless(os.path.exists(UPSTREAM), "run `make fetch` first")
class Rebuild(unittest.TestCase):
    def test_two_builds_are_the_same(self):
        def build(out):
            subprocess.run([sys.executable, os.path.join(HERE, "build_data.py"),
                            "--br", os.path.join(UPSTREAM, "pt_BR", "pt_BR"),
                            "--pt", os.path.join(UPSTREAM, "pt_PT", "pt_PT"), "-o", out],
                           check=True, capture_output=True)
            files = {}
            for folder, _, names in os.walk(out):
                for name in names:
                    path = os.path.join(folder, name)
                    with open(path, "rb") as f:
                        files[os.path.relpath(path, out)] = f.read()
            return files

        with tempfile.TemporaryDirectory() as one, tempfile.TemporaryDirectory() as two:
            first = build(one)
            self.assertEqual(first, build(two))
            self.assertIn(os.path.join("pt-BR", "dictionary.dict"), first)


if __name__ == "__main__":
    unittest.main()
