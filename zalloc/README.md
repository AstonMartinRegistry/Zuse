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

### Reusing buffer slots

**The earlier win against mimalloc reversed when we changed how the application managed buffers.** Four workers each handed off 80 buffers to the next worker. Each buffer was checked byte for byte. The [fixed-slot implementation](../docs/samples/slots/main.rs) either dropped each buffer or cleared it for reuse. Lengths stayed fixed per slot or rotated while preserving total bytes.

| Confirmation workload | Fresh vs mimalloc | Reuse vs mimalloc | Reuse vs System |
|:--|--:|--:|--:|
| Fixed lengths | 0.956× | 0.932× | 1.014× |
| Rotating lengths | 0.877× | 0.905× | 1.002× |

Ratios above one favor guarded zalloc. Mimalloc won 11 of 12 unpaced reuse pairs. Reusing buffers alone improved System throughput by 9.4% for fixed lengths and 6.7% for rotating lengths. Under pacing, all three allocators delivered nearly identical throughput. The [first study](../docs/samples/slots/primary-0.csv), [confirmation](../docs/samples/slots/confirm-0.csv) and [paced comparison](../docs/samples/slots/paced-0.csv) cover 360 processes across three files per stage, including 64-slot controls.

A separate [36-process comparison](../docs/samples/slots/calibration.csv) used the same CPU pair and input seeds for both programs, with fresh allocation in both. At 80 slots, guarded zalloc reached 1.655× mimalloc in the original push-and-drain test and 0.921× in the fixed-slot test. The drivers differ in several ways, so reuse alone cannot explain the reversal. Benchmark the actual buffer lifecycle before choosing an allocator. Run `python3 scripts/slots.py` to check the data.

### Saturated response buffers

With four workers, 512 slots each and 15.75 MiB queued, removing the pauses between batches gave guarded zalloc **1.614× delivered throughput vs mimalloc** (range 1.397–1.756×) and **1.382× vs System**. It won six of six paired comparisons against each allocator. All 737,280 responses passed byte and digest checks. The 18 fresh processes used new seeds and different CPU pairs from the paced run, so the difference between the two studies cannot be attributed to pacing alone. [First order](../docs/samples/steady-A.csv) · [Reverse](../docs/samples/steady-B.csv).

This models a worker that constantly hands off newly allocated buffers. Each wave fills the queue before consumption begins. There is no disk or network traffic. With workers still alive after 125 ms, median RSS was 25,036 KiB for zalloc, 25,070 for mimalloc and 4,562 for System. Measure response rate and memory together before trying this patch on a busy server.

### How queue depth changes the result

Four workers exchanged buffers across six queue depths. The unpaced version won all 36 pairs against mimalloc. With a fixed arrival rate, the largest measured advantage over System was 0.6%. For a server with time between requests, keeping System may save memory at almost the same delivery rate.

| Slots per worker | Unpaced vs mimalloc | Unpaced vs System | Paced vs mimalloc | Unpaced idle KiB, zalloc / System |
|--:|--:|--:|--:|--:|
| 32 | 1.663× | 1.028× | 1.013× | 3,746 / 3,396 |
| 40 | 1.543× | 1.028× | 1.022× | 4,096 / 3,654 |
| 64 | 1.542× | 1.018× | 1.001× | 4,688 / 4,404 |
| 80 | 1.446× | 1.089× | 1.006× | 5,256 / 4,510 |
| 128 | 1.735× | 1.225× | 1.048× | 8,250 / 4,486 |
| 256 | 1.542× | 1.311× | 1.047× | 12,908 / 4,496 |

The [paced harness](../docs/samples/depth/paced.rs) allowed 5.5 µs per response between wave starts. The [unpaced harness](../docs/samples/depth/unpaced.rs) started each wave immediately after the last. Each condition used the same seeds and CPU pair across the three allocators. All 8,847,360 responses from 216 processes passed byte and digest checks. The [raw samples](../docs/samples/depth/cross-0.csv) and five companion CSVs can be checked with `python3 scripts/depth.py`. These measurements do not establish a universal queue threshold.

A [second comparison](../docs/samples/depth/boundary/boundary-0.csv) held the six new seeds and CPU assignments fixed across 64 and 80 slots. At 64 slots the unpaced result against System reversed to 0.97× (two wins in six). At 80 slots zalloc reached 1.12× System and 1.53× mimalloc. Paced delivery at 80 was within 0.2% of both. All 72 additional processes passed their checks.

### Safety and remaining work

A separate Linux run passed 52 optimized tests and 47 tests in a checked configuration, with overlapping coverage. Ten 90-second [cross-thread handoff trials](verify_handoff.rs) transferred 459,743,232 vectors. The receiver checked bytes, enlarged the vectors, rechecked contents and released them while threads were repeatedly replaced. Eight more five-minute trials with seeds 913110–913117 verified another 1,104,281,600 handoffs and 997,650,110,390 original payload bytes. These tests use guarded.patch. No global allocator is installed by the toolkit.

Tests cover the observed startup schedules, exercised alignment and resize cases, thread exit and a bounded set of memory patterns. Other interleavings, untested platforms, different fork callbacks, process-wide allocation failures and long-term retention remain open. No general memory safety proof or sanitizer clearance is claimed. A production decision requires independent allocator review, platform-specific checks and an application-level comparison under the actual memory ceiling.
