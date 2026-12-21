![Crates](../art/crates.svg)

# zembed · CPU embeddings

**Zuse patch** · Zuse supplies a patch to upstream code. The original project retains its own authorship. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **1.371× short prose, 1.483× paragraphs**

**Patch**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.35× short prose, 1.49× paragraphs** · Original study baseline — Hugging Face TEI 1.10.1, MiniLM CPU inference.

**When to use it**

Pack short CPU embedding requests when they vary in length and padding wastes computation.

Apply patches 01, 02 and 03 in order on text-embeddings-inference e5bae877d23aa17f2f5d44717efb0a7c72e7de44. The candidate packs short f32 CPU BERT mean-pooled requests with a block-diagonal mask.

The opt-ins are TEI_CPU_UNPAD=1, TEI_CPU_GROUP=1 and TEI_CPU_PACK=2. The cap is 128 total tokens across two to four requests. Verify isolation, positions and mixed raw outputs. These are CPU inference timings.

```text
░░▒▒▓▓██    ZEMBED
```
