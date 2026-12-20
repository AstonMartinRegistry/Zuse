![Systems](../art/systems.svg)

# zalloc · Thread-local allocator

**Experimental crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.078×** · Baseline — mimalloc, nine workloads.

Test the delayed patch in isolation. A startup stress test timed out.

The Linux v3 allocator uses thread-local heaps, sharded free lists and abandoned-segment adoption. It is separate from the installed Zuse library. Do not use it as a production default.

See [historical design notes](NOTES.md). Source snapshot 5e83769. Optional delayed.patch measured 7.83% over mimalloc on nine workloads and an inconclusive 0.57% over v3. A forced startup schedule timed out. Later dense-allocation policies caused sparse-memory regressions. Recheck startup, alignment, cross-thread frees, RSS and long-running stress.

```text
░░▒▒▓▓██    ZALLOC
```
