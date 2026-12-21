![Crates](../art/crates.svg)

# ztoken · BERT WordPiece

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**12.96–14.40× · first ID batch, full development stack** · Baseline — Hugging Face tokenizers 0.23.2.

[Compare established options and Zuse results](../docs/CHOICES.md#bert-tokenization)

**Real-world example**

A search indexer needs BERT token IDs for batches of documents. Use the released encoder for highlighting offsets.

Keep the released encoder when exact token IDs and offsets matter.

For the full development stack, start with SBrandeis PR 2893 at 7ad599ee6582dd9b27e6982aa3fde94245bbcd75. Apply 01-guarded.patch in the tokenizers directory. Verify base.sha256 after that first step.

Apply 02-starter.patch and place default.bin in tk-encode/src/normalizers/. Regenerate with generate.rs against the same guarded dependency versions. Projected offsets matched on the sampled documents. The development API returns IDs only. The original fallback had 142 scalar classification differences. The third patch restores the older model’s punctuation rules when explicitly enabled.

### Smaller change for released tokenizers

Use [wordpiece-0232.patch](wordpiece-0232.patch) alone against unmodified tokenizers 0.23.2 to test a reusable UTF-8 scratch string and one vocabulary lookup per probe. This independent experiment keeps the released API. It achieved **1.051–1.058×** warm ID throughput on 3,005 new rows across five groups. Books and README lines sometimes gained less than 3%. The 12.96–14.40× measurement above uses a different development stack.

Each run matched 14,282 encoding checks with and without special tokens, plus 88 direct WordPiece cases covering unknown tokens, boundaries and Unicode. Token strings, byte offsets and masks were checked outside the timed region. The scratch variant matched stock retained string capacities on 40 fragmented inputs. Each process used eight alternating pairs per group. [Forward](fixed-forward.txt) · [Reverse](fixed-reverse.txt) · [Capacity checks](capacity.txt). In the capacity file the last six columns are total and maximum bytes for stock, an earlier rejected variant and the fixed variant. Total process memory and the full upstream suite remain unverified.

### BERT 0.23.2 compatibility

Apply [03-punctuation.patch](03-punctuation.patch) after the first two patches. Place [bert_release.bin](bert_release.bin) beside tk-encode/src/pre_tokenizers/bert.rs and enable the tk-encode feature `release-bert-punctuation`. Keep the existing rules for models expecting newer behavior. The [generator](generate_punctuation.rs) uses unicode_categories 0.1.1 with a candidate/ source tree. Verify the 8,064-byte output against the checked-in table and [compare every scalar](verify_punctuation.rs) with the released tokenizer aliased to legacy.

The combined chain matched all 1,112,064 single-scalar probes and 316,032 row and configuration checks, including 21 affected Unicode fixture lines. Offset checks used independently projected ranges. This development API has no native original offsets. Cache fingerprints and untested model configurations still warrant review.

On BERT-base-uncased, 800 rows per group, no added special tokens, the first owned ID batch after model loading reached 12.96–14.40× across books, manuals and multilingual text. Both tokenizers loaded before timing. Each sample used a fresh process and verified the other implementation after timing. Twelve alternating pairs per group, repeated with reversed group order. [Run one](../docs/samples/fresh-manual.txt) · [Run two](../docs/samples/fresh-multi.txt). Values are elapsed nanoseconds. This includes upstream PR 2893, the development architecture and all three patches. It does not isolate Zuse’s share. Repeated warm calls were highly order-sensitive ([first](../docs/samples/id-book.txt), [repeat](../docs/samples/id-multi.txt)). Keep the released API for applications requiring native offsets.

```text
░░▒▒▓▓██    ZTOKEN
```
