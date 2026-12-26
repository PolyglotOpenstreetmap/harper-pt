# SPDX-License-Identifier: Apache-2.0
# After the Makefile of sk-spell/harper-sk, copyright 2026 Branislav Klocok.
#
# Rebuild the Portuguese data for Harper from the hunspell dictionaries of VERO (Brazil) and
# Projecto Natura (Portugal), both taken from LibreOffice/dictionaries.
#
#   make               fetch + build
#   make fetch         clone or update the two dictionaries
#   make build         regenerate the data
#   make freq-classes  regenerate data/frequency/classes.tsv (after a build)
#   make check         unit tests, then hold data and plugin against hunspell
#
# To build against an existing checkout instead of cloning:
#   make build UPSTREAM=../dictionaries

DICTIONARIES_URL ?= https://github.com/LibreOffice/dictionaries.git
FREQ_URL ?= https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018
UPSTREAM ?= upstream/dictionaries
DATA     ?= data
PYTHON   ?= python3
ACCEPTS  ?= plugin/target/release/examples/accepts

BR = $(UPSTREAM)/pt_BR/pt_BR
PT = $(UPSTREAM)/pt_PT/pt_PT
# The OpenSubtitles frequency lists (content CC BY-SA 4.0). Not committed.
FREQ_LISTS = pt_br_full.txt pt_full.txt

# Lazy, so that it names the checkout `make fetch` has just made. Only commits that touch the two
# dictionaries count.
REV = $(shell git -C $(UPSTREAM) log -1 --format='%h (%ad)' --date=short -- pt_BR pt_PT 2>/dev/null || echo unknown)

.PHONY: all fetch build freq-classes test precision coverage check

all:
	$(MAKE) fetch
	$(MAKE) build

# LibreOffice has the dictionaries of sixty languages; only two folders are checked out.
fetch:
	@if [ -d "$(UPSTREAM)/.git" ]; then \
	  echo "updating $(UPSTREAM)"; git -C "$(UPSTREAM)" pull --ff-only; \
	else \
	  echo "cloning into $(UPSTREAM)"; \
	  git clone --filter=blob:none --sparse "$(DICTIONARIES_URL)" "$(UPSTREAM)" && \
	  git -C "$(UPSTREAM)" sparse-checkout set pt_BR pt_PT; \
	fi

build:
	$(PYTHON) scripts/build_data.py --br $(BR) --pt $(PT) -o $(DATA) --source-rev "$(REV)"
	@echo "built from LibreOffice/dictionaries $(REV)"

pt_br_full.txt:
	curl -sSfL -o $@ "$(FREQ_URL)/pt_br/pt_br_full.txt"

pt_full.txt:
	curl -sSfL -o $@ "$(FREQ_URL)/pt/pt_full.txt"

freq-classes: $(FREQ_LISTS)
	$(PYTHON) scripts/freq_classes.py --br pt_br_full.txt --pt pt_full.txt \
	  -o $(DATA)/frequency/classes.tsv

test:
	$(PYTHON) -m unittest discover -s scripts -p 'test_*.py'

precision:
	$(PYTHON) scripts/check_data.py precision --dialect pt-BR --hunspell $(BR)
	$(PYTHON) scripts/check_data.py precision --dialect pt-PT --hunspell $(PT)

coverage: $(FREQ_LISTS)
	cd plugin && cargo build --release --example accepts
	$(PYTHON) scripts/check_data.py coverage --dialect pt-BR --hunspell $(BR) \
	  --words pt_br_full.txt --accepts $(ACCEPTS)
	$(PYTHON) scripts/check_data.py coverage --dialect pt-PT --hunspell $(PT) \
	  --words pt_full.txt --accepts $(ACCEPTS)

check: test precision coverage
