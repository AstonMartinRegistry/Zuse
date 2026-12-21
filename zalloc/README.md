![Systems](../art/systems.svg)

# zalloc · Thread-local allocator

**Experimental crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**Experimental · 1.047× across nine tests** · Baseline — mimalloc 0.1.52, nine workloads.

[Compare established options and Zuse results](../docs/CHOICES.md#memory-allocation)

**Real-world example**

A job runner creates short-lived objects across threads. Test real traffic before changing allocators.

Keep mimalloc for response buffers. The original allocator below can hang if a multithreaded process forks during startup. The separately tested patch remains experimental.

The Linux v3 allocator uses thread-local heaps, sharded free lists and abandoned-segment adoption. It is separate from the installed Zuse library. Do not use it as a production default.

See [historical design notes](NOTES.md). Source snapshot 5e83769. Optional delayed.patch measured 7.83% over mimalloc on nine workloads. A forced startup schedule timed out. Later dense-allocation policies caused sparse-memory regressions. Recheck startup, alignment, cross-thread frees, RSS and long-running stress.

### Guarded candidate

[guarded.patch](guarded.patch) applies to this directory alone on Linux. It already includes the delayed policy. Apply it in a disposable checkout. The default toolkit never installs an allocator.

Registration now precedes heap creation. Reentrant and failed registration can return null. Cached large mappings require completed registration and at most 12.5% excess length at checkout. TLS key acquisition precedes heap reservation. A failed attachment returns the empty heap to the pool. A large-only process may bypass the cache.

The candidate passed 40 startup child probes, 10 concurrent startup rounds, four forced deadlock schedules, core tests in two feature configurations, fork churn, memory and diagnostic tests. After 256 forced key creation failures it had acquired no heaps. After 256 attachment failures it retained one reusable slot. Both recovered. Infallible allocation can abort on null. No general guarantee covers arbitrary fork callbacks, alternate libc implementations or allocation before exec.

[Forward](../docs/samples/v3-pairs.csv) · [Reverse](../docs/samples/v3-back.csv) contain case, allocator, median ns, minimum ns, iterations and peak KiB. Eight alternating process pairs per case with 11 timed iterations per process. The geometric mean of median paired speed ratios was 1.047× vs mimalloc 0.1.52. Tree allocation reached 1.24× while the eight-worker case fell to 0.974×. [File bursts](../docs/samples/v3-traffic.csv) fell as low as 0.291× mimalloc. Reuse buffers where possible.

```text
░░▒▒▓▓██    ZALLOC
```
