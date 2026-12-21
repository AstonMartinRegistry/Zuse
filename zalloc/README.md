![Systems](../art/systems.svg)

# zalloc · Thread-local allocator

**Experimental crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**Experimental · 1.047–1.049× across nine tests** · Baseline — mimalloc 0.1.52, nine workloads.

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

## Review of the guarded version

**Keep mimalloc as the comparison for allocation-heavy services.** The guarded version consistently won tree construction and small-object churn here. It lost on eight-worker tasks, producer/consumer traffic and fresh file buffers. The application decides the trade-off. Neither the crate as checked in nor the separate patch has production clearance.

An independent [three-allocator comparison](../docs/samples/allocator-three.csv) used six fresh process groups per case with all six allocator orders. Every process timed 11 executions after a warmup. The speed columns divide competitor time by guarded zalloc time, then take the median of the six paired ratios. Above one favors zalloc. Peak memory is the median process high-water mark in MiB including warmup.

| Workload | vs mimalloc 0.1.52 | Wins / 6 | vs Rust System | Peak MiB, zalloc / mimalloc |
|:--|--:|--:|--:|--:|
| Small-object churn | 1.112× | 6 | 1.619× | 3.07 / 6.71 |
| Tree | 1.229× | 6 | 1.470× | 5.98 / 10.78 |
| Producer and consumer | 0.980× | 0 | 3.443× | 3.31 / 7.07 |
| Strings | 1.038× | 6 | 1.175× | 3.08 / 8.79 |
| JSON | 0.998× | 2 | 1.329× | 3.14 / 6.88 |
| Web | 1.019× | 6 | 1.859× | 12.13 / 17.18 |
| Web tasks | 1.076× | 6 | 1.964× | 16.27 / 21.08 |
| Four workers | 1.041× | 4 | 1.555× | 109.29 / 157.04 |
| Eight workers | 0.974× | 1 | 1.512× | 103.14 / 99.12 |
| **Geometric mean** | **1.049×** | **37 / 54** | **1.686×** | |

The timing harness consumes the workload result but does not log a full-size checksum per timed run. Functional checks run separately. Scheduling affects the unbounded inbox in the four- and eight-worker cases. Peak memory in the four-worker test was 3.25× System by paired ratio. In the separate [file-serving comparison](../docs/samples/reuse.txt), equal buffer reuse delivered only 0.934× mimalloc. The lowest observed fresh-buffer ratio was 0.291× on a screening case and 0.307× on the reserved wide case.

### Controlling the backlog

A second experiment fixed the live queued payload and compared 54 processes on the same two logical CPUs per run. The worker count describes application threads. Each process transferred 40,960 responses. All 2,211,840 responses passed the test’s byte-pattern and digest checks. [First order](../docs/samples/pace-A.csv) · [Reverse](../docs/samples/pace-B.csv).

| Workers and total queued payload | Active speed vs mimalloc | Delivered speed including pacing | Idle RSS in KiB, zalloc / mimalloc / System |
|:--|--:|--:|--:|
| 4, 0.984 MiB | 1.348× | 1.001× | 3,736 / 10,748 / 3,408 |
| 4, 15.75 MiB | 1.436× | 1.047× | 25,126 / 25,072 / 4,514 |
| 8, 15.75 MiB | 1.504× | 1.076× | 23,324 / 25,134 / 6,668 |

Idle memory was sampled 125 ms after draining with the workers still alive. After joining workers in the two deep cases, zalloc fell to 8,358 and 4,558 KiB. A service with persistent workers may retain substantially more memory than System. The 12.5% policy limits excess size at cache checkout. It does not bound resident memory. Run `python3 scripts/allocators.py` at the repository root to recalculate these results.

### Saturated response buffers

With four workers, 512 slots each and 15.75 MiB queued, removing the pauses between batches gave guarded zalloc **1.614× delivered throughput vs mimalloc** (range 1.397–1.756×) and **1.382× vs System**. It won six of six paired comparisons against each allocator. All 737,280 responses passed byte and digest checks. The 18 fresh processes used new seeds and different CPU pairs from the paced run, so the difference between the two studies cannot be attributed to pacing alone. [First order](../docs/samples/steady-A.csv) · [Reverse](../docs/samples/steady-B.csv).

This models a worker that constantly hands off newly allocated buffers. Each wave fills the queue before consumption begins. There is no disk or network traffic. With workers still alive after 125 ms, median RSS was 25,036 KiB for zalloc, 25,070 for mimalloc and 4,562 for System. Measure response rate and memory together before trying this patch on a busy server.

### Safety and remaining work

A separate Linux run passed 52 optimized tests and 47 tests in a checked configuration, with overlapping coverage. Ten 90-second [cross-thread handoff trials](verify_handoff.rs) transferred 459,743,232 vectors. The receiver checked bytes, enlarged the vectors, rechecked contents and released them while threads were repeatedly replaced. These tests use guarded.patch. No global allocator is installed by the toolkit.

Tests cover the observed startup schedules, exercised alignment and resize cases, thread exit and a bounded set of memory patterns. Other interleavings, untested platforms, different fork callbacks, process-wide allocation failures and long-term retention remain open. No general memory safety proof or sanitizer clearance is claimed. A production decision requires independent allocator review, platform-specific checks and an application-level comparison under the actual memory ceiling.
