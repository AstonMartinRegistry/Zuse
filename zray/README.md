![Systems](../art/systems.svg)

# zray · Ray queries

**Zuse** · Zuse supplies this implementation. Compare it against the named baseline on your inputs. [Attribution](../NOTICE.md)

**Standalone crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**0.978× default, 1.025× native** · Baseline — Morton encoding by shifts and masks in spread10.

[Timing records and earlier results](../docs/samples/selected-six-7229113/#component-measurements)

**When to use it**

Keep shifts and masks by default. Test the table with deployment flags and include index construction in the timing.

For a single query, scanning the input can be cheaper than building an index.

The spatial query kernel uses a 4 KiB Morton spreading table to reduce repeated bit manipulation. The source already includes table.patch.

The default build was 2.2% slower across 28 cases. The native build gained 2.5%. Every case matched the reference answers. Compare the complete build and query workload on the deployment CPU.

```text
░░▒▒▓▓██    ZRAY
```
