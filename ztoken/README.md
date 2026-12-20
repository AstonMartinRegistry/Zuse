![Crates](../art/crates.svg)

# ztoken · BERT WordPiece

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.185×** · Baseline — Guarded BERT patch, 20 locales.

Try for multilingual WordPiece encoding after checking offset requirements.

Start with SBrandeis PR 2893 at 7ad599ee6582dd9b27e6982aa3fde94245bbcd75. Apply 01-guarded.patch in the tokenizers directory. Verify base.sha256 after that first step.

Apply 02-starter.patch and place default.bin in tk-encode/src/normalizers/. Regenerate with generate.rs against the same guarded dependency versions. The table gained 18.5% on 20 locales over guarded. Projected offsets matched on the sampled documents. The development API returns IDs only. Eleven legacy punctuation differences remain inherited from the underlying tokenizer.

```text
░░▒▒▓▓██    ZTOKEN
```
