# Frequency classes

`classes.tsv` tells the plugin how common a word form is in each of the two countries, in four
coarse classes, so that among suggestions of the same kind the common word comes first.

| Class | The form ranks among the most frequent forms of the list |
|---|---|
| 3 | 2,000 |
| 2 | 20,000 |
| 1 | 200,000 |
| 0 | lower, not in the list, or not a word of that dialect |

The columns are the word, its class in Brazil and its class in Portugal. Only forms of the word
lists (`data/pt-BR`, `data/pt-PT`) are listed, lowercased, so every form comes from the
dictionaries. The class is the only thing taken from the frequency lists.

## Source and licence

The classes are derived from the two Portuguese OpenSubtitles frequency lists of
[hermitdave/FrequencyWords](https://github.com/hermitdave/FrequencyWords)
(`content/2018/pt_br/pt_br_full.txt` and `content/2018/pt/pt_full.txt`), whose content is licensed
under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). `classes.tsv` is therefore
licensed under CC BY-SA 4.0 as well. It changes the lists by reducing the counts to the rank
classes above and keeping only forms that the dictionaries contain. See [`NOTICE`](../../NOTICE).

## Regenerating

```sh
make freq-classes
```

This downloads the lists if they are not there. `plugin/build.rs` turns the file into an FST map
at build time. The weekly rebuild does not touch it: words added to the dictionaries later have
class 0 until someone regenerates it.
