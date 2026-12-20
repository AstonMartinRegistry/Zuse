![Systems](../art/systems.svg)

# zalloc · Thread-local allocator

**Experimental crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**Hold · 1.078× measured** · Baseline — mimalloc 0.1.52, nine workloads.

[Compare established options and Zuse results](../docs/CHOICES.md#memory-allocation)

**Real-world example**

A job runner creates many short-lived objects across threads. Keep mimalloc while fork safety remains unresolved.

Keep mimalloc in production. A child process hung when a multithreaded parent forked during allocator initialization and the child allocated before exec.

The Linux v3 allocator uses thread-local heaps, sharded free lists and abandoned-segment adoption. It is separate from the installed Zuse library. Do not use it as a production default.

See [historical design notes](NOTES.md). Source snapshot 5e83769. Optional delayed.patch measured 7.83% over mimalloc on nine workloads. A forced startup schedule timed out. Later dense-allocation policies caused sparse-memory regressions. Recheck startup, alignment, cross-thread frees, RSS and long-running stress.

```text
░░▒▒▓▓██    ZALLOC
```
