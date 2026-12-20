![Z4](../art/z4.svg)

# zray · Ray queries

**Standalone crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

The spatial query kernel uses a 4 KiB Morton spreading table to reduce repeated bit manipulation. The source already includes table.patch.

The lookup measured 2.3–3.0% overall across two build profiles. The original harness checked 57,344 reference answers and 192,000 adversarial queries per profile. Full oracle fixtures are held separately. Verify build cost and query cost together.

```text
░░▒▒▓▓██    Z4    /    ZRAY
```
