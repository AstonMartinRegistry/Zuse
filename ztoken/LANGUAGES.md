# ztoken · Language results

[Back to ztoken](README.md)　 /　 [Paired samples](README.md#comparison-with-tokenizers-100)　 /　 [Input counts](../docs/samples/bert-languages.csv)

Each cell shows **forward / reverse throughput** against tokenizers 1.0.0, using the same model on both sides. Each language has one input file. The last row weights files equally. The five additional books in the broader BERT and MiniLM test are excluded here.

## Chinese text

The Traditional Chinese locale file contained 3,923 messages. BERT-base-uncased reached **3.15–3.16×**. Switching the model to multilingual BERT changed that to **1.72× cased** and **3.11–3.13× uncased**.

A separate test used 2,077 previously unseen messages from four Simplified and Traditional Chinese catalogs in Django and Python documentation. All ID streams matched, including each row length.

| Tokenizer | Forward | Reverse |
|:--|--:|--:|
| BERT-base-Chinese | 1.852× | 1.821× |
| Multilingual BERT, cased | 1.825× | 1.855× |
| Multilingual BERT, uncased | 3.392× | 3.362× |

[Chinese samples](../docs/samples/bert-han.csv) use eight alternating pairs per catalog. The repeat reversed model, catalog and starting binary order. Each ratio compares the same tokenizer configuration. A higher ratio alone cannot tell you which model suits Chinese best.

## Per-language results

| Language | Rows | BERT uncased | MiniLM | mBERT cased | mBERT uncased |
|:--|--:|--:|--:|--:|--:|
| **Locale text** | | | | | |
| Bulgarian | 2,656 | 3.61× / 3.60× | 2.87× / 2.86× | 2.03× / 2.00× | 3.89× / 3.90× |
| Bengali | 2,437 | 2.19× / 2.18× | 1.83× / 1.83× | 1.94× / 1.95× | 2.21× / 2.24× |
| Czech | 4,768 | 3.05× / 3.03× | 2.31× / 2.29× | 2.07× / 2.04× | 3.07× / 3.10× |
| Spanish | 4,924 | 3.91× / 3.85× | 2.68× / 2.69× | 2.27× / 2.27× | 3.99× / 4.03× |
| Persian | 848 | 2.43× / 2.48× | 1.94× / 1.98× | 1.69× / 1.74× | 2.53× / 2.53× |
| Finnish | 2,718 | 3.64× / 3.64× | 2.51× / 2.55× | 2.16× / 2.14× | 3.70× / 3.60× |
| Hungarian | 5,760 | 2.99× / 2.97× | 2.28× / 2.26× | 1.94× / 1.95× | 3.02× / 3.04× |
| Indonesian | 13,104 | 2.99× / 2.99× | 2.10× / 2.08× | 1.87× / 1.88× | 3.05× / 3.06× |
| Georgian | 3,257 | 2.49× / 2.48× | 1.86× / 1.87× | 1.87× / 1.88× | 2.46× / 2.46× |
| Dutch | 8,002 | 3.58× / 3.59× | 2.54× / 2.54× | 2.17× / 2.22× | 3.69× / 3.64× |
| Polish | 7,741 | 3.16× / 3.11× | 2.21× / 2.23× | 2.00× / 2.01× | 3.20× / 3.19× |
| Portuguese (Brazil) | 3,792 | 3.93× / 3.89× | 2.75× / 2.73× | 2.22× / 2.21× | 4.01× / 4.01× |
| Romanian | 3,049 | 3.58× / 3.51× | 2.73× / 2.71× | 2.21× / 2.22× | 3.57× / 3.59× |
| Serbian | 4,531 | 2.91× / 2.91× | 2.11× / 2.14× | 1.81× / 1.81× | 3.08× / 3.05× |
| Swedish | 7,157 | 3.18× / 3.19× | 2.26× / 2.26× | 2.00× / 2.01× | 3.25× / 3.23× |
| Tamil | 8,368 | 2.20× / 2.18× | 1.78× / 1.77× | 1.89× / 1.89× | 2.17× / 2.17× |
| Thai | 4,891 | 4.43× / 4.42× | 3.06× / 3.08× | 2.10× / 2.06× | 4.31× / 4.27× |
| Turkish | 12,818 | 2.80× / 2.77× | 1.96× / 1.98× | 1.80× / 1.83× | 2.80× / 2.82× |
| Ukrainian | 15,306 | 2.69× / 2.67× | 2.09× / 2.10× | 1.86× / 1.83× | 2.77× / 2.76× |
| Traditional Chinese | 3,923 | 3.15× / 3.16× | 2.36× / 2.37× | 1.72× / 1.72× | 3.13× / 3.11× |
| **Wikipedia** | | | | | |
| Arabic | 215 | 3.53× / 3.53× | 3.49× / 3.49× | 2.13× / 2.16× | 3.68× / 3.68× |
| German | 511 | 6.61× / 6.48× | 5.92× / 5.96× | 3.06× / 3.06× | 7.25× / 7.15× |
| Greek | 426 | 4.36× / 4.39× | 4.30× / 4.29× | 2.14× / 2.14× | 4.72× / 4.69× |
| English | 371 | 9.55× / 9.50× | 7.76× / 7.79× | 4.23× / 4.32× | 9.17× / 9.29× |
| French | 847 | 6.30× / 6.30× | 5.77× / 5.85× | 2.82× / 2.85× | 6.87× / 6.87× |
| Hebrew | 504 | 3.37× / 3.36× | 3.28× / 3.25× | 2.06× / 2.07× | 3.51× / 3.50× |
| Hindi | 88 | 4.36× / 4.33× | 3.98× / 3.90× | 2.21× / 2.33× | 4.52× / 4.37× |
| Japanese | 155 | 2.44× / 2.43× | 2.26× / 2.25× | 1.63× / 1.63× | 2.45× / 2.43× |
| Korean | 298 | 2.85× / 2.85× | 2.84× / 2.85× | 1.82× / 1.83× | 2.89× / 2.89× |
| Russian | 232 | 4.21× / 4.18× | 3.93× / 3.98× | 2.17× / 2.15× | 4.50× / 4.48× |
| Vietnamese | 210 | 3.98× / 3.98× | 3.93× / 3.91× | 2.35× / 2.34× | 4.36× / 4.36× |
| **All 31 files** | 123,907 | 3.49× / 3.47× | 2.80× / 2.81× | 2.10× / 2.10× | 3.58× / 3.57× |

## Method

The two [cased](https://huggingface.co/google-bert/bert-base-multilingual-cased/tree/3f076fdb1ab68d5b2880cb87a0886f315b8146f8) and [uncased](https://huggingface.co/google-bert/bert-base-multilingual-uncased/tree/7cbf9a625e29989f6b9c6c2fa68234c304f7e38f) multilingual BERT models have 119,547 and 105,879 vocabulary entries. BERT-base-uncased and MiniLM share a 30,522-entry vocabulary. Each model processed 123,907 nonempty lines in the table.

Both binaries used the same Cargo release driver on Linux with Rust 1.100.1 and one pinned Xeon Platinum 8488C thread. The sibling thread was reserved. We measured warm encoding and ID hashing with no automatic special tokens. Each process discarded one warmup then took the median of three passes. Each file used six alternating pairs. The repeat reversed file order within groups and switched the starting binary. We report the median paired ratio for each file and the geometric mean across files.

Run from the Zuse root to recompute the published results from process medians. The source corpora stay in the research workspace.

```sh
python3 scripts/bert_ids.py
python3 scripts/bert_languages.py --check
```

## Unicode stress checks

For each multilingual model we ran 34,533 mixed-script and boundary probes plus 1,112,489 scalar and punctuation probes. The latter included each valid Unicode scalar between two letters, except the line-feed delimiter. Tests included combining marks, controls, Hangul, Han characters and word-length boundaries.

Across both models the default configuration matched 1.0.0, and the optional compatibility configuration matched 0.23.2, for **2,294,044 comparisons** including repeated probes. For example, cased multilingual BERT produced `[169, 100]` for `a` followed by U+061D under 1.0.0 and `[100]` with legacy punctuation. These targeted cases do not estimate how often a real index will change.

The five-model total also includes ordinary file checks, punctuation probes for BERT and MiniLM, and Chinese stress inputs. This coverage excludes native offsets, empty rows and automatic special-token handling.
