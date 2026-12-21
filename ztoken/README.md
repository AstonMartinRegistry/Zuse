![Crates](../art/crates.svg)

# ztoken · BERT WordPiece

**Zuse + upstream** · The full stack includes upstream WordPiece changes.

**3.396–3.402× BERT, 2.773–2.776× MiniLM** · Hugging Face tokenizers 1.0.0, warm IDs, full stack

**When to use it**

Use for repeated WordPiece ID batches without offsets. Keep legacy punctuation off as tested. Enabling it can change IDs for 142 characters compared with 1.0.0.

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

<details>
<summary>Model results and multilingual tests</summary>

| Model and paired samples | Files | Forward | Reverse | IDs checked |
|:--|--:|--:|--:|--:|
| [BERT-base-uncased](../docs/samples/bert-v1.csv) | 36 | 3.396× | 3.402× | 3,891,500 |
| [MiniLM-L6-v2](../docs/samples/minilm-v1.csv) | 36 | 2.776× | 2.773× | 32,069,120 |
| [Multilingual BERT, cased](../docs/samples/mbert-cased-v1.csv) | 31 | 2.097× | 2.104× | 1,244,977 |
| [Multilingual BERT, uncased](../docs/samples/mbert-uncased-v1.csv) | 31 | 3.581× | 3.572× | 1,129,341 |

Every timed file matched [Hugging Face tokenizers 1.0.0](https://docs.rs/crate/tokenizers/1.0.0) on every ID and row length. These are **warm, single-threaded throughput ratios** with automatic special tokens off. They exclude model loading, inference and byte offsets. MiniLM pads or truncates each row to 128 tokens.

Benchmark each model on the languages you serve. On 3,923 Traditional Chinese lines, BERT-base-uncased reached 2.62–2.63× and cased multilingual BERT reached 1.72×.

[Compare all 31 languages and the separate Chinese test](LANGUAGES.md). The 36-file set adds five books to the 31 language files.

</details>

## Choose punctuation rules

| Your application needs | Setting | Evidence |
|:--|:--|:--|
| The token IDs used by 1.0.0 | Leave `release-bert-punctuation` **off** | The default build matched 1.0.0 in 3,054,498 row comparisons across five models. |
| Compatibility with an index built using 0.23.2 | Enable `tk-encode/release-bert-punctuation` | Earlier timings used this option. It matched the older rules on targeted tests and can differ from 1.0.0 on 142 known characters. |
| Original byte offsets for highlighting | Keep an encoder that returns native offsets | This development path returns IDs only. |

The 36 timed files did not expose the difference between punctuation modes. The current BERT and MiniLM comparison checks the default setting on 305 additional probe rows per model before timing. These include 142 characters between letters, 142 cases with marks and 21 further probes. Validate your own model, including special tokens, before changing an existing index.

## Test the patches

<details>
<summary>Patch order, files and verification steps</summary>

Use a disposable checkout of [the pinned upstream commit](https://github.com/huggingface/tokenizers/commit/7ad599ee6582dd9b27e6982aa3fde94245bbcd75). These patches are outside Zuse’s default dependency graph.

1. From the upstream `tokenizers/` directory, check and apply [01-guarded.patch](01-guarded.patch) using the [patch guide](../docs/VERIFY.md#dependency-patches). Verify [base.sha256](base.sha256) after this step.
2. Apply [02-starter.patch](02-starter.patch) and place [default.bin](default.bin) in `tk-encode/src/normalizers/`. Regenerate the table with [generate.rs](generate.rs) if the normalization dependencies change.
3. Apply [03-punctuation.patch](03-punctuation.patch) and put [bert_release.bin](bert_release.bin) in `tk-encode/src/pre_tokenizers/`. The feature is optional. [Generate](generate_punctuation.rs) and [verify](verify_punctuation.rs) the 8,064-byte table with the pinned legacy rules.
4. Compare all IDs and lengths with your existing tokenizer before timing. Use the [language report](LANGUAGES.md#method) to check the published calculations.

Keep the standalone 0.23.2 patch separate from this three-patch experiment.

</details>

[Current benchmark method](LANGUAGES.md#method) · [Earlier legacy punctuation run](../docs/samples/selected-six-7229113/#component-measurements)
