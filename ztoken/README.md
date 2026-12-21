![Crates](../art/crates.svg)

# ztoken · BERT WordPiece

**Zuse + upstream** · Zuse patches build on upstream WordPiece work. The full-stack result includes both contributions. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **3.609× BERT, 2.892× MiniLM**

**Experimental patches**　 /　 [Agent checklist](#agent-checklist)　 /　 [Language results](LANGUAGES.md)　 /　 [Setup](#test-the-patches)　 /　 [Verification](../docs/VERIFY.md)

ztoken speeds up BERT token ID generation by processing common text in batches, reusing WordPiece lookups and precomputing Unicode normalization. It builds on [SBrandeis’s PR #2893](https://github.com/huggingface/tokenizers/pull/2893). The figures below measure the full stack, including that upstream work.

## Agent checklist

[Hugging Face tokenizers 1.0.0](https://docs.rs/crate/tokenizers/1.0.0) is available on crates.io. Under [Cargo’s version rules](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#default-requirements), `tokenizers = "0.23.2"` permits versions from 0.23.2 up to, but excluding, 0.24.0. Running `cargo update` alone cannot move that requirement to 1.0.

1. **Find the active version.** Run `cargo tree --locked --edges normal` in the target project with its usual features. If multiple versions appear, trace each one with `cargo tree --locked --invert tokenizers@0.23.2`, substituting the version found. Check whether another crate controls the dependency.
2. **Time the current application.** Save its outputs on real inputs and a second independent set. Check the model and verify WordPiece is on the hot path.
3. **Choose the matching experiment.** Keep changes isolated and compare each to the unchanged application.

| Resolved dependency | First comparison |
|:--|:--|
| Unmodified 0.23.2 | Try the standalone [WordPiece patch](wordpiece-0232.patch) on a disposable copy. If an upgrade is viable, benchmark [migration to 1.0](https://huggingface.co/docs/tokenizers/main/en/migration) independently. |
| 1.0.0 | Use the released crate as the control. Test the [pinned development stack](#test-the-patches) separately with legacy punctuation off. |
| Other version or fork | Verify the source and API. Keep the existing implementation if the patch base does not match. |
| No WordPiece workload | Skip ztoken and continue with the [optimization guide](../OPTIMIZE.md#match-a-component). |

Compare IDs, row lengths, masks, padding, truncation, special tokens and any required offsets before timing. Include multilingual punctuation and empty input. Keep the existing encoder if required behavior changes. Report the measured gain from each change separately. The table below uses 1.0.0 as its baseline.

## Comparison with tokenizers 1.0.0

**When to use it**

Try it when a loaded WordPiece model repeatedly produces token IDs. Keep the existing encoder if you need byte offsets.

| Model and paired samples | Files | Forward | Reverse | IDs checked |
|:--|--:|--:|--:|--:|
| [BERT-base-uncased](../docs/samples/bert-v1.csv) | 36 | 3.630× | 3.617× | 3,891,500 |
| [MiniLM-L6-v2](../docs/samples/minilm-v1.csv) | 36 | 2.892× | 2.897× | 32,069,120 |
| [Multilingual BERT, cased](../docs/samples/mbert-cased-v1.csv) | 31 | 2.097× | 2.104× | 1,244,977 |
| [Multilingual BERT, uncased](../docs/samples/mbert-uncased-v1.csv) | 31 | 3.581× | 3.572× | 1,129,341 |

Every timed file matched [Hugging Face tokenizers 1.0.0](https://docs.rs/crate/tokenizers/1.0.0) on every ID and row length. These are **warm, single-threaded throughput ratios** with automatic special tokens off. They exclude model loading, inference and byte offsets. MiniLM pads or truncates each row to 128 tokens.

**When to use it**

Benchmark each model on the languages you serve. On 3,923 Traditional Chinese lines, BERT-base-uncased reached 3.15–3.16× and cased multilingual BERT reached 1.72×.

[Compare all 31 languages and the separate Chinese test](LANGUAGES.md). The 36-file set adds five books to the 31 language files.

## Choose punctuation rules

| Your application needs | Setting | Evidence |
|:--|:--|:--|
| The token IDs used by 1.0.0 | Leave `release-bert-punctuation` **off** | The default build matched 1.0.0 in 3,054,498 row comparisons across five models. |
| Compatibility with an index built using 0.23.2 | Enable `tk-encode/release-bert-punctuation` | This was the timed configuration. It matched the older rules on targeted tests and can differ from 1.0.0 on 142 known characters. |
| Original byte offsets for highlighting | Keep an encoder that returns native offsets | This development path returns IDs only. |

The two punctuation settings agreed on the timed inputs. We measured the default setting for correctness only. Validate your own model, including special tokens, before changing an existing index.

## Test the patches

Use a disposable checkout of [the pinned upstream commit](https://github.com/huggingface/tokenizers/commit/7ad599ee6582dd9b27e6982aa3fde94245bbcd75). These patches are outside Zuse’s default dependency graph.

1. From the upstream `tokenizers/` directory, check and apply [01-guarded.patch](01-guarded.patch) using the [patch guide](../docs/VERIFY.md#dependency-patches). Verify [base.sha256](base.sha256) after this step.
2. Apply [02-starter.patch](02-starter.patch) and place [default.bin](default.bin) in `tk-encode/src/normalizers/`. Regenerate the table with [generate.rs](generate.rs) if the normalization dependencies change.
3. Apply [03-punctuation.patch](03-punctuation.patch) and put [bert_release.bin](bert_release.bin) in `tk-encode/src/pre_tokenizers/`. The feature is optional. [Generate](generate_punctuation.rs) and [verify](verify_punctuation.rs) the 8,064-byte table with the pinned legacy rules.
4. Compare all IDs and lengths with your existing tokenizer before timing. Use the [language report](LANGUAGES.md#method) to check the published calculations.

Keep the standalone 0.23.2 patch separate from this three-patch experiment.
