![Crates](../art/crates.svg)

# ztoken · BERT WordPiece

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**3.62–3.63× BERT · 2.89–2.90× MiniLM** vs [tokenizers 1.0.0](https://docs.rs/crate/tokenizers/1.0.0). Warm token IDs only. [Selective highlighting](#highlight-only-matching-documents) uses a separate baseline.

[Compare established options and Zuse results](../docs/CHOICES.md#bert-tokenization)

## Comparison with tokenizers 1.0.0

**Real-world example**

A search indexer turns multilingual documents into BERT IDs or pads MiniLM inputs to 128 tokens. Check punctuation rules before switching.

The full development stack includes [upstream PR 2893](https://github.com/huggingface/tokenizers/pull/2893), all three Zuse patches and the optional 0.23.2 punctuation rules. The [two-patch comparison](#zuse-gain-over-upstream) measures a different question, how much Zuse added to the PR itself.

| Model and paired samples | Forward | Reverse | IDs checked | Files won per run |
|:--|--:|--:|--:|--:|
| [BERT-base-uncased](../docs/samples/bert-v1.csv) | 3.630× | 3.617× | 3,891,500 | 36/36 |
| [all-MiniLM-L6-v2](../docs/samples/minilm-v1.csv) | 2.892× | 2.897× | 32,069,120 | 36/36 |

MiniLM shared the BERT vocabulary and preprocessing. Its configuration truncated or padded each row to 128 tokens. These results cover tokenization only. We did not time generating embeddings, model inference or original-document offsets.

For each model, every ID and row length on 250,540 nonempty lines matched both 1.0.0 and 0.23.2. On a separate set of 305 punctuation probes selected for known differences, the opt-in rules matched 0.23.2 throughout and differed from 1.0.0 on 299 rows. Keep the 1.0.0 rules if that is the behavior your application expects.

Both sides used the same Cargo release driver, Rust 1.100.1 and single-threaded encoding on a Xeon Platinum 8488C. Automatic special tokens were disabled. We timed warm encoding and ID hashing, excluding file reads and model loading. Each input group ran on a pinned CPU with its sibling reserved. The repeat reversed file order within each group and switched which binary ran first. Each file had six alternating process pairs. After one warmup per process, we used the median of three passes, then the median paired ratio per file and the geometric mean across files. Run `python3 scripts/bert_ids.py` to verify the tables.

## Selective highlighting and setup

**Real-world example**

A search indexer collects BERT token IDs for every document and highlights only matching rows. Use the released encoder when most rows need offsets.

Keep the released encoder when exact token IDs and offsets matter.

For the full development stack, start with SBrandeis PR 2893 at 7ad599ee6582dd9b27e6982aa3fde94245bbcd75. Apply 01-guarded.patch in the tokenizers directory. Verify base.sha256 after that first step.

Apply 02-starter.patch and place default.bin in tk-encode/src/normalizers/. Regenerate with generate.rs against the same guarded dependency versions. Projected offsets matched on the sampled documents. The development API returns IDs only. The original fallback had 142 scalar classification differences. The third patch restores the older model’s punctuation rules when explicitly enabled.

## Zuse gain over upstream

The two Zuse patches together delivered **29.8–29.9% more throughput** than [SBrandeis’s PR 2893](https://github.com/huggingface/tokenizers/pull/2893) alone. Both sides include upstream bulk normalization. Zuse adds fast paths for word splitting and WordPiece lookup, plus a normalization table. These two runs used the same 36 files as the [released tokenizer comparison](#historical-bert-ids-only).

**Real-world example**

An indexer already using the upstream development code needs BERT IDs for multilingual text. The two Zuse patches won on 35 of 36 files in each run.

| Input | Files | Forward | Reverse |
|:--|--:|--:|--:|
| Locale text | 20 | 1.211× | 1.211× |
| Wikipedia text | 11 | 1.503× | 1.506× |
| Books | 5 | 1.239× | 1.245× |
| All files | 36 | **1.298×** | **1.299×** |

Every token ID and row length matched the pinned PR. The slowest file reached 0.988× in the first run and the minimum was 0.997× in the repeat. We used the same ID-only timing procedure described below. [Paired samples](../docs/samples/bert-pr.csv) include separate development timings for this comparison. Run `python3 scripts/bert_ids.py` to recalculate both tables. Neither table includes the third punctuation patch or measures native offsets.

## Historical BERT IDs only

**20.31–20.46×** the throughput of Hugging Face tokenizers 0.23.2 `encode_fast` for BERT-base-uncased on 36 files. This figure covers the full development stack, including upstream PR 2893 and the first two Zuse patches. The [direct comparison](#zuse-gain-over-upstream) measures how much the two patches added.

**Real-world example**

An indexer needs BERT token IDs from 36 files. This earlier stack included upstream work and differed on some punctuation.

| Input | Files | Forward | Reverse |
|:--|--:|--:|--:|
| Locale text | 20 | 17.09× | 16.94× |
| Wikipedia text | 11 | 26.10× | 26.05× |
| Books | 5 | 24.60× | 24.25× |
| All files | 36 | **20.46×** | **20.31×** |

Every token ID and row length matched across these files. Other inputs exposed punctuation differences. This run predates the [compatibility patch](#bert-0232-compatibility). The development API returns IDs only. For native byte offsets, see [selective highlighting](#highlight-only-matching-documents).

The test encoded nonempty lines with no added special tokens. Timing included checking IDs and excluded reading files and loading models. Each process ran one warmup and three timed passes. We used the median elapsed time per process, the median ratio of six alternating pairs per file, then the geometric mean across files. The repeat reversed file order. Recalculate the [per-file timings](../docs/samples/bert-ids.csv) with `python3 scripts/bert_ids.py`.

### Smaller change for released tokenizers

Use [wordpiece-0232.patch](wordpiece-0232.patch) alone against unmodified tokenizers 0.23.2 to test a reusable UTF-8 scratch string and one vocabulary lookup per probe. This independent experiment keeps the released API. It achieved **1.051–1.058×** warm ID throughput on 3,005 new rows across five groups. Books and README lines sometimes gained less than 3%. The 12.96–14.40× measurement below covers the first batch after loading a different development stack.

Each run matched 14,282 encoding checks with and without special tokens, plus 88 direct WordPiece cases covering unknown tokens, boundaries and Unicode. Token strings, byte offsets and masks were checked outside the timed region. The scratch variant matched stock retained string capacities on 40 fragmented inputs. Each process used eight alternating pairs per group. [Forward](fixed-forward.txt) · [Reverse](fixed-reverse.txt) · [Capacity checks](capacity.txt). In the capacity file the last six columns are total and maximum bytes for stock, an earlier rejected variant and the fixed variant. Total process memory and the full upstream suite remain unverified.

### BERT 0.23.2 compatibility

Apply [03-punctuation.patch](03-punctuation.patch) after the first two patches. Place [bert_release.bin](bert_release.bin) beside tk-encode/src/pre_tokenizers/bert.rs and enable the tk-encode feature `release-bert-punctuation`. Keep the existing rules for models expecting newer behavior. The [generator](generate_punctuation.rs) uses unicode_categories 0.1.1 with a candidate/ source tree. Verify the 8,064-byte output against the checked-in table and [compare every scalar](verify_punctuation.rs) with the released tokenizer aliased to legacy.

The combined chain matched all 1,112,064 single-scalar probes and 316,032 row and configuration checks, including 21 affected Unicode fixture lines. Offset checks used independently projected ranges. This development API has no native original offsets. Cache fingerprints and untested model configurations still warrant review.

On BERT-base-uncased, 800 rows per group, no added special tokens, the first owned ID batch after model loading reached 12.96–14.40× across books, manuals and multilingual text. Both tokenizers loaded before timing. Each sample used a fresh process and verified the other implementation after timing. Twelve alternating pairs per group, repeated with reversed group order. [Run one](../docs/samples/fresh-manual.txt) · [Run two](../docs/samples/fresh-multi.txt). Values are elapsed nanoseconds. This includes upstream PR 2893, the development architecture and all three patches. It does not isolate Zuse’s share. Repeated warm calls were highly order-sensitive ([first](../docs/samples/id-book.txt), [repeat](../docs/samples/id-multi.txt)). Keep the released API for applications requiring native offsets.

```text
░░▒▒▓▓██    ZTOKEN
```

## Highlight only matching documents

A search service knows the target vocabulary ID in advance. It can collect token IDs for every document, load the released encoder on the first hit and request original byte offsets only for matching rows. On each hit, compare both ID vectors. A false negative in the first pass could still hide a hit. Use the released encoder directly for guaranteed highlighting or whenever all rows need offsets.

| Workload | Hits | Speed including startup and teardown |
|:--|--:|--:|
| Book lines, father | 51 / 6,000 | 2.256–2.263× |
| Rust documentation, rust | 672 / 6,000 | 2.128–2.184× |
| Book lines, the | 2,774 / 6,000 | 1.176–1.193× |
| Multilingual articles, period | 265 / 298 | 0.616–0.639× |
| Book lines, all offsets | 6,000 / 6,000 | 0.734–0.743× |

The baseline was the faster of tokenizers 0.23.2 encode and encode_fast plus selective encode, selected by median full-stream time. Two passes with eight rotating process groups each used 12 disjoint batches. Input reading and vocabulary-ID discovery were outside timing. Validation matched all IDs and byte offsets on 12,298 held-out rows. The two sparse cases maintained a lead from batch four. Lazy loading delayed the first matching batch to about 25 ms versus 3.4 ms with both models ready.

On a separate 785-title batch with 48 matches, the already-loaded hybrid reached 6.74–6.93×. Including both model loads took 72 ms vs 48 ms for the released encoder, with about 21.85 vs 14.7 MiB peak process memory including verification. Keep the released path for one-off jobs. See [stream A](../docs/samples/highlight/times-0.txt), [stream B](../docs/samples/highlight/times-1.txt), [startup A](../docs/samples/highlight/cold-0.txt) and [startup B](../docs/samples/highlight/cold-1.txt). Recalculate with `python3 scripts/highlight.py`.

### First highlight after startup

When first-hit latency matters, load both encoders before accepting traffic. In a [separate test](../docs/samples/highlight/staged.rs), four batches of 500 documentation lines had no matches. Switching vocabulary IDs in batch five produced the first hit. Across all 6,000 rows, 449 required highlights.

| Strategy | Ready in ms | First matching batch in ms | Whole stream in ms | Process CPU in ms | Peak MiB |
|:--|--:|--:|--:|--:|--:|
| Released encode_batch, two threads | 23 | 16.0–16.2 | 224–229 | 420–427 | 18.1 |
| Load offset encoder on first hit | 46 | 23.4–23.5 | 99–100 | 106–107 | 20.5 |
| Load both serially up front | 71 | 3.4 | 104–105 | 112 | 22.8 |
| Load both concurrently up front | 60–61 | 3.35–3.41 | 95–96 | 139–141 | 24.9 |

Starting both loaders together delivered **2.35–2.36×** the throughput of the fastest released strategy for this delayed-hit stream and **1.64–1.67×** for mixed queries with 1,409 matches. Serial loading removed the same first-hit stall with less CPU. With offsets for every book line, concurrent loading fell to 0.72–0.74×. The first-hit times exclude startup. Whole-stream wall time includes model loads and drops. Process CPU includes setup outside that interval.

[Forward](../docs/samples/highlight/staged-0.txt) and [reverse](../docs/samples/highlight/staged-1.txt) used eight rotating groups each. Two-thread configurations shared one physical core. The comparison selects the fastest median of released encode, encode_fast with offset recovery and two-thread encode_batch, then takes the median paired ratio. Recalculate with `python3 scripts/highlight.py`. A separate parity pass checked all 12,298 rows. The two-model setup still depends on the development stack.
