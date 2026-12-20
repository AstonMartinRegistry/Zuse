# zalloc: our own global allocator, from scratch

`zalloc::ZAlloc` is a general-purpose `GlobalAlloc` written from scratch in stable Rust. Its only runtime
dependency is `libc` (for `mmap`/`munmap`/`mremap`/`madvise` and `pthread_key_*`). It takes design ideas from
Rattle's verified heap and from the mimalloc paper's free-list sharding, but no code from either. The
`mimalloc` and `serde_json` crates are optional (`--features bench`) and only the benchmark binaries use them.

```rust
#[global_allocator]
static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;
```

## Design

| Piece | File | What it does |
| --- | --- | --- |
| Size classes | `src/sizes.rs` | 84 classes. 8-byte steps up to 64 (a 24-byte `Box` stays 24 B, the lesson from `alloc/NOTES.md`). 16-byte steps up to 512. 8 classes per doubling up to 8 KiB, then 4 per doubling up to 128 KiB. Every power of two is exact, so `Vec`/`String` doubling never rounds up. A 129-entry table serves sizes up to 1 KiB; above that, `leading_zeros`. |
| Segments, pages | `src/segment.rs` | A segment is 2 MiB and 2 MiB-aligned. It holds 32 small pages of 64 KiB (classes up to 8 KiB) or 4 medium pages of 512 KiB (up to 128 KiB). The header sits in the first 4 KiB, so every page start is 4 KiB-aligned. Masking an address finds the segment; a shift finds the page. |
| Page free lists | `segment.rs` | Each page has `free` (owner only, LIFO; local frees push here), `thread_free` (an atomic push-only stack that other threads CAS onto; its low bit is `FULL`), and the uncut tail `capacity..reserved`. That tail is cut 4 KiB at a time, so pages are touched lazily. |
| Per-thread heap | `src/heap.rs` | Per class: a queue of pages with room and a list of full pages, plus recent bins, a hint bitmap, and the heap's segments. |
| Large blocks | `src/large.rs` | Over 128 KiB, or aligned over 4 KiB: one `mmap` each, with a 16-byte header (base, length) just before the block. `realloc` uses `mremap`, so a growing `Vec` moves by page table, not memcpy. Up to 16 freed mappings (at most 16 MiB each, 64 MiB in total) are cached; a new block reuses one of at most 2x its size, realloc growth one of up to 4x. |
| Spare segments | `segment.rs` | Empty segments are kept up to a learned limit (see the Rattle mapping below) and otherwise unmapped. |
| Debug checks | `src/checks.rs` | `--features debug-checks` adds canaries after each block, double-free detection (a tagged word in freed blocks), and checks that a freed pointer is a block start in a live page. Any violation aborts with a message. |

### Fast paths

- **alloc** (`align <= 16`, size <= 128 KiB): class lookup, a TLS read, `heads[c]`, then pop `page.free` and `used += 1`. There are no atomics.
- **dealloc**: mask to the segment and shift to the page. If `segment.owner == my heap` and the page isn't marked full, push onto `page.free` and `used -= 1`. If `used` reaches 0 the page retires. There are no atomics.
- **Cross-thread free** (tokio task handoff): pre-read the owner and class, then CAS onto `page.thread_free`. Nothing in the segment is touched after the CAS, because once the block is published the owner may empty and unmap the segment. If the CAS cleared `FULL`, the freeing thread sets the class's bit in the owner heap's `hints`.

### Slow path (`generic`)

The slow path tries, in order:

1. Pop from the recent bin, or reopen it.
2. If the class's hint bit is set, move full pages back to the queue once a remote free has cleared their `FULL` bit.
3. Walk the queue. For each page, collect `thread_free` into `free`, extend from the uncut tail, or mark the page full with a CAS from null to `FULL`. If that CAS fails, a free just arrived, so collect again.
4. Adopt one abandoned segment.
5. Take a new page: from one of the heap's segments, else a spare segment, else `mmap`.

A sweep runs every 8 page gains plus one per 4 pages held. It rescans all full lists, frees pages that other threads emptied, and adopts an abandoned segment.

### Other operations

- **realloc** recomputes the route, which is a pure function of the layout.
  - Class to class: if the new size fits the block and at most half would be left over, it returns the same pointer, growing or shrinking in place.
  - Large to large: `mremap`.
  - Otherwise: allocate, copy, free.
- **alloc_zeroed**: blocks over 1 KiB are cut straight from a fresh page's never-touched tail, with no memset (Rattle `page.rt` `cut_zeros`). The page's `fresh` bit is cleared once the page is ever freed. Fresh `mmap`s are zero. Cached large mappings get a memset.
- **Huge pages**: a heap asks for transparent huge pages only after it has taken 2 plain segments (the first two heaps) or 4 (later heaps), following Rattle's `size_to_map`. `madvise(MADV_HUGEPAGE)` is issued *before* the first touch of a fresh segment. My first version advised after writing the header, which faulted a 4 KiB page into the range, and the kernel then never gave it a huge page.

## Which Rattle files inspired what

Sources read: `rattle/library/heap/README.md` and `src/{size,recent,page,local,stack,abandoned,vacant}.rt`, plus `page/{word,remote}.rt`.

| Mechanism in zalloc | Rattle source | Differences |
| --- | --- | --- |
| 2 MiB segments; 64 KiB / 512 KiB pages; page names its heap | `size.rt` (`SEGMENT`, `SMALL_PAGE_SHIFT`, `MEDIUM_PAGE_SHIFT`), `README` ("A page names its heap") | Ownership is per segment (`Segment::owner`), not per page. Classes are my own, denser for web sizes. |
| Recent bins: up to 8 blocks per class up to 1 KiB, kept from full pages and other heaps' pages; a ninth free gives back all and closes the bin until the pages run short | `recent.rt` (`BINS`, `MOST`, `pop`/`push`/`take`/`open`), and its call sites in `local.rt` (`free_slowly`, `allocate_generic`) | Same rule. 44 bins (my classes up to 1 KiB). |
| Frees from other threads don't wait for the owner | `stack.rt`, `page/remote.rt` (swap-then-link with a `PENDING` link) | I use a lock-free CAS push instead of swap-then-link, so the owner never spins on a half-written link (on 2 shared cores a preempted pusher could stall it). `FULL` lives in the low bit, as `word.rt` keeps flags in the low bits. |
| Full pages, and a free that tells the owner | `page/remote.rt` `mark_full`/`free_remote` (delayed list) | Instead of a delayed-free list on the heap: a hint bitmap per heap, plus a full-list rescan in every sweep as a backstop. |
| Cut 4 KiB at a time; `cut_zeros` for zeroed blocks | `page.rt` `extend`, `cut_zeros` | Same idea. My threshold is over 1 KiB. |
| Sweep pacing (8 gains, +1 per 4 pages); look for emptied pages; reclaim abandoned | `local.rt` `sweep_if_due`, `free_empty_pages` | Same pacing constants. |
| Abandoned segments after thread exit, reclaimed by other threads | `abandoned.rt`, `README` ("segments with live blocks stay behind") | Much simpler: one locked list. A heap adopts a whole segment when it needs pages, or when it frees a block into an abandoned segment (later frees there are then local). Rattle uses 4,096 hinted stacks and per-page lending. |
| Learned number of spare empty segments | `vacant.rt` (`Spares`, `MOST = 64`, `ROUND = 16`, "keep one more each time a segment is needed after one was given up") | Same rule. I first kept "given up" as a flag rather than a count, so the limit learned too slowly. In web_tasks that unmapped 55 segments; with a count, 17. |
| Huge pages once a heap shows it fills segments | `local.rt` `size_to_map` (`FEWEST_PLAIN`, `MOST_PLAIN`, `LAST_EARLY`) | Medium segments count toward the threshold and get huge pages for every heap. Leaving them small cost ~75k page faults per full web_tasks run, against ~2k. |

From the mimalloc paper I used only the *idea* of free-list sharding: per-page local, thread-free and allocation lists. There is no code from mimalloc.

## Safety argument

- **Block ownership.** A block is in exactly one place: handed out, on its page's `free` (only the owner touches it), on `thread_free` (pushed with a Release CAS, taken whole by the owner's Acquire swap), or in one thread's recent bin. `used` counts every block not on `free`, so a page with `used > 0` can't be released, and a remote freer's segment can't be unmapped before its CAS. This is why `push_remote` reads `owner` and `class` *before* the CAS: I caught that race in review. The push-only stack plus take-all has no ABA problem.
- **Owner check.** `segment.owner == tls_heap()` holds only on the owner thread. Only the owner sets the field to itself (on new segment or adoption) and only the owner clears it (on abandon or segment release). Other threads read it atomically and never touch owner-only fields. `in_full` is read only after the owner check succeeds.
- **Heap lifetime.** Heaps live in pool mappings that are never unmapped, and fields are reset individually (atomics atomically). A stale owner pointer from a remote free can therefore always take a hint; the worst case is a spurious rescan. There is no per-value keying: `ZAlloc` is a zero-sized handle and all state is global or per thread. That rules out the use-after-free that `alloc/REVIEW.md` F1 found, and `tests/direct.rs::values_may_move_and_drop` checks it.
- **TLS.** `thread_local!` with `const` init of a `Cell<*mut Heap>` and no `Drop`: no allocation and no destructor registration in TLS. Thread exit uses a `pthread_key` destructor. glibc runs these after all `__cxa_thread_atexit` (Rust TLS) destructors, so teardown frees still go through the heap first. The destructor first sets the TLS slot to a `DEAD` sentinel. After that, frees go through `thread_free` and allocations through a spin-locked orphan heap, so late destructors that allocate are safe and never re-register.
- **Abandonment and adoption.** Abandonment flushes the recent bins, collects every page, and releases empty pages and segments. It then clears `owner` (Release) and pushes the segment to the abandoned list under a lock. An adopter takes it under the same lock, which gives happens-before for every page field. Nothing allocates inside the allocator: only `mmap`-family calls, `pthread_*` (glibc's own internals) and `sched_yield`.
- **Routing.** alloc, dealloc and realloc all derive the same route (class or large) from the layout. For `align > 16`, dealloc always computes the block start (`block_of`), so in-place realloc of an over-aligned block is safe.
- **Unsafe code.** Every `unsafe` block has a `// SAFETY:` comment and a `debug_assert!` of its invariant, either in the block or right before it (checked by script). Examples: owner and in-use checks on page-queue operations, segment-magic checks on frees, route/fit checks in `class_alloc`, and alignment and range checks in `os.rs`/`large.rs`. All tests also pass in debug mode.

## Tests (`cargo test --release -j1 --features bench`; also in debug, and with `bench,debug-checks`)

| Binary | Global allocator | Tests |
| --- | --- | --- |
| lib unit | n/a | Classes tight and ordered for every size 0..=128 KiB |
| `global_zalloc.rs` | ZAlloc | 16: the shared `alloc/tests/common` suite, the extra suite, and a check that zalloc is really in use |
| `global_system.rs` | System | 15: the same suites; pins `GOLDEN` and `WEB_GOLDEN` |
| `direct.rs` | System (ZAlloc called as a value) | 8 |
| `tokio_handoff.rs` | ZAlloc | 2 |
| `debug_checks.rs` | ZAlloc (`--features debug-checks`) | 5 |
| `rss_zalloc.rs`, `rss_system.rs` | ZAlloc / System | No harness: run alone so RSS readings mean something |

What the suites cover:

- **Shared suite** (from `alloc/tests/common`):
  - workload checksums equal glibc's exactly;
  - randomized stress, single and 4 threads;
  - cross-thread raw frees with alignments up to 4096, and Boxes/Vecs both ways;
  - 200 short threads;
  - TLS destructors that allocate and free during teardown;
  - ZSTs, a 64 MiB block and an impossible request;
  - alignments up to 4096;
  - realloc grow/shrink up to 3 MiB checking every byte.
- **Extra suite** (`tests/common/extra.rs`):
  - every size 1..=4096 and ±1 around every class boundary up to 2 MiB+1, times every alignment 1..=4096, alternating alloc and alloc_zeroed, with overlap checks;
  - alloc_zeroed after dirty reuse;
  - a 3 MB `Vec` and a 300 KB `String` grown by push, then shrunk in steps;
  - the web workloads' checksums equal glibc's.
- **direct.rs**: the checker on 8 threads with ZAlloc as a value; values moved and dropped; size 0 at alignments up to 8192; every boundary × alignment up to 8192 grown by realloc against System copies; in-place realloc rules; `mremap` growth; zeroed blocks after dirty reuse; impossible requests return null.
- **tokio_handoff.rs**: a 4-worker runtime where 32 producer tasks allocate Vec/String/Box, yield, and send through `tokio::sync::mpsc` to a consumer that checks and drops them; the test asserts cross-thread drops happened. Also `spawn_blocking` threads that come and go.
- **debug_checks.rs**: a double free, a one-byte overflow and an interior-pointer free each abort with the right message (in child processes); normal stress passes with checks on.
- **RSS tests**, run serially in their own processes:

  | Scenario | zalloc | glibc |
  | --- | --- | --- |
  | 800 short threads (thread churn) | flat at 12.9 → 12.9 MiB | 21 → 37–46 MiB |
  | 40 rounds of 50k blocks filled on A, freed on B | flat | flat |
  | 30 producers that exit before their 20k blocks are freed | flat | flat |

**Valgrind memcheck** on the release binaries `direct`, `global_zalloc`, `tokio_handoff` and `rss_zalloc` (`--fair-sched=yes`): 0 errors. Valgrind sees our segments as plain mmap memory, so it can catch wild accesses to unmapped memory and uninitialised reads, but not use-after-free *inside* our heap; `debug-checks` covers that. No exotic syscalls are used.

Repeat runs: `global_zalloc`, `tokio_handoff` and `direct` × 8 each, 0 failures.

## Benchmarks (quick smoke only; the coordinator runs the real ones)

`cargo build --release -j1 --features bench`, then `./target/release/bench_{system,mimalloc,zalloc} [--quick] [case]`.

Output is `case,variant,median_ns,min_ns,iterations,peak_rss_kb`. That is one column more than the brief's format: peak RSS is `VmHWM`, reset per case through `/proc/self/clear_refs`. Setting `ZALLOC_STATS=1` makes `bench_zalloc` print segment counters.

Cases:

- `churn`, `tree`, `prodcon`, `strings`: copied from `alloc/src/workloads.rs`.
- `web_tasks`: the boxed-closure task-migration workload that another agent added to `alloc/src/workloads.rs` (renamed here).
- `json`: `serde_json` parse/modify/serialize of 16 generated documents.
- `web` (new): two workers. Each request:
  - parses a JSON body, upper-cases its names and builds 8 header pairs;
  - makes 1–3 Zipf-sized buffers (16 B–64 KiB, grown 512 B at a time as a body would be);
  - serializes a JSON response;
  - keeps a session string in a 512-entry random-replacement cache.

  Responses, buffers and headers go to the *other* worker in batches of 64 through a mutex (one lock per batch, so the channel doesn't dominate), and are dropped there.

Quick mode, 2 interleaved passes, median of 11 (pass 1 / pass 2). The machine is 2 shared cores with load ~2 from other agents; whole runs swing by up to 2× from minute to minute, so treat differences under ~5% as noise.

| case | glibc | mimalloc | zalloc | zalloc vs mimalloc |
| --- | --- | --- | --- | --- |
| churn | 440 / 439 µs | 282 / 284 µs | **265 / 269 µs** | −6% |
| tree | 214 / 215 µs | 163 / 161 µs | **142 / 139 µs** | −13% |
| prodcon | 2.25 / 2.16 ms | 1.46 / 1.49 ms | **1.43 / 1.44 ms** | −2% |
| strings | 2.25 / 2.24 ms | 1.78 / 1.78 ms | **1.76 / 1.77 ms** | −1% |
| json | 758 / 749 µs | **481 / 474 µs** | 483 / 492 µs | +2% (noise) |
| web | 83.7 / 83.3 ms | 46.4 / 46.9 ms | 46.7 / 47.1 ms | 0% (serde/memcpy-bound) |
| web_tasks | 14.3 / 14.1 ms | 10.0 / 10.0 ms | **9.6 / 9.9 ms** | −3% |

Peak RSS in quick mode, in KiB:

| case | glibc | mimalloc | zalloc |
| --- | --- | --- | --- |
| churn, tree, strings, json | 2.6–3.2k | 6.8–9.1k | 2.8–3.7k |
| web | 8.7–9.8k | 21.5–23.5k | 25–29.5k |
| web_tasks | 36.5k | 35.8k | 54.8k |

At full size, web_tasks peaks at ~195 MiB for zalloc and 167–200 MiB for mimalloc, with time within noise (~100 ms).

Instruction counts (callgrind, deterministic, so not affected by machine noise): zalloc runs fewer than mimalloc. web_tasks is 1.51 G against 1.58 G instructions, and json 83.6 M against 86.3 M. The allocator inlines into `__rust_alloc`/`__rust_dealloc`.

Page faults, which were the real gap: mimalloc runs on transparent huge pages (~140 faults per run). zalloc went from 18–30k faults to ~2–6k on web_tasks once huge pages were advised before first touch, and down to ~140 if every segment asks for huge pages.

**Honest verdict:** in this smoke run zalloc matches or beats mimalloc on every case. It is clearly ahead on allocation-bound micro-workloads (tree −13%, churn −6%) and within noise on json, web and prodcon. It beats glibc by 1.3× to 1.8× everywhere. zalloc uses less memory than mimalloc on small programs but more on the quick web_tasks, where unused spare segments and huge-page segments stay resident. These are 2-core, noisy smoke numbers; the coordinator's serial runs should confirm them.

## Known limitations

- **Linux/glibc only.** It needs `mremap` and `MADV_HUGEPAGE`, and relies on glibc running `pthread_key` destructors after Rust's TLS destructors. Other platforms would need a different thread-exit hook.
- **Fork:** `pthread_atfork` handlers (registered once per process image, v3) hold every global lock across `fork()`. A fork in the instant between `pthread_key_create` and the handler registration of the very first heap leaves that child without handlers for its own later forks.
- **Abandoned segments are only reclaimed when some live heap needs pages, sweeps, or frees into them.** In an idle process their memory stays mapped.
- **Empty pages inside a live segment are never purged** (no `MADV_DONTNEED`).
  - Spare segments: up to the learned limit (at most 64, 128 MiB of address space) are kept, but only 32 (64 MiB) keep their pages resident; the others are purged with `MADV_DONTNEED` when they are kept (v3). The round-based decay unmaps unused spares eventually, but not on a timer.
  - Cached large mappings (≤ 64 MiB) stay resident. A new block takes a cached mapping of at most 2x its size; only `realloc` growth takes one of up to 4x (v3; it was 4x for every block, `amp`: 514 MiB RSS for 128 MiB live).
  - There is no `trim()` API yet.
- **Each class a heap uses pins at least one page** (64 KiB small, 512 KiB medium). With huge pages that memory is fully resident, which is why web_tasks RSS is higher at small scale.
- **Classes stop at 128 KiB.** Above that every allocation is its own `mmap`, softened by the 8-slot cache and `mremap`.
- **Over-aligned requests:**
  - Alignments over 4 KiB always take the large path.
  - Over-aligned requests whose rounded size isn't a multiple of the alignment waste up to `align - 8` bytes.
  - `mremap` is used only for alignments ≤ 4 KiB.
- **Cross-thread frees are batched per page** (one CAS for up to 32 blocks). A thread that frees remote blocks and then goes idle (no allocation slow path, no exit) keeps up to 31 of them in its batch and up to 8 per class in its recent bins, so their pages stay in use until it allocates again or exits.
- **Release of an abandoned segment by its last free is best effort.** The `ab_live`/`ab_freed` count misses frees that race with abandonment or a reap (review v2: 452 of 1500 rounds with 8 freers left an empty abandoned segment). Those segments are given back by the next allocating heap that reaps (`sweep`, adoption), so they are bounded by the abandoned list, but they stay mapped until then.
- **Huge-page RSS trade-off.** The policy trades RSS for fewer faults; `HUGE_PAGES` in `segment.rs` turns it off.
- **Detection limits.** valgrind cannot see logical use-after-free inside the allocator. `debug-checks` catches double frees, overflows into the slack after a block, interior-pointer frees, and (v3) a dealloc whose size differs from the size recorded in the block's last 4 bytes (recorded when the block has room), but not an overflow of an exact-fit block, or a double free after the block was reused.
- **No `target-cpu=native` and no `.cargo/config.toml`.** Not needed.
