![Crates](../art/crates.svg)

# ztoken · BERT WordPiece

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**Hold · punctuation differs** · Baseline — Hugging Face tokenizers 0.23.2.

[Compare established options and Zuse results](../docs/CHOICES.md#bert-tokenization)

**Real-world example**

A search engine tokenizes multilingual documents for BERT. Keep the released tokenizer when punctuation or highlight offsets matter.

Keep the released encoder when exact token IDs and offsets matter.

Start with SBrandeis PR 2893 at 7ad599ee6582dd9b27e6982aa3fde94245bbcd75. Apply 01-guarded.patch in the tokenizers directory. Verify base.sha256 after that first step.

Apply 02-starter.patch and place default.bin in tk-encode/src/normalizers/. Regenerate with generate.rs against the same guarded dependency versions. Projected offsets matched on the sampled documents. The development API returns IDs only. Eleven legacy punctuation differences remain inherited from the underlying tokenizer.

```text
░░▒▒▓▓██    ZTOKEN
```
