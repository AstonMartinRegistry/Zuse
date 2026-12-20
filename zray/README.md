![Systems](../art/systems.svg)

# zray · Ray queries

**Standalone crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.023–1.030×** · Baseline — Morton encoding by shifts and masks in spread10.

**Real-world example**

A molecular viewer casts thousands of rays through the same atoms. A spatial index can pay off when many rays share one scene.

When a simulation moves the atoms, a lookup table can speed up rebuilding the spatial index. The measured result above covers the table optimization. For a single click, scanning the atoms can be cheaper than building an index.

The spatial query kernel uses a 4 KiB Morton spreading table to reduce repeated bit manipulation. The source already includes table.patch.

The lookup measured 2.3–3.0% overall across two build profiles. The original harness checked 57,344 reference answers and 192,000 adversarial queries per profile. Full oracle fixtures are held separately. Verify build cost and query cost together.

```text
░░▒▒▓▓██    ZRAY
```
