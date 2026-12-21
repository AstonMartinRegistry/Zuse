# Automatic selection on the allocation application

The build-time selector chose packaged `zsystem` on Apple Silicon. The full workload reached **1.317×** the stock Rust baseline, winning 12 of 12 pairs. This measures one application. The [six-program Linux results](../../selected-six-b41b11c/) remain separate.

| Input | Stock median | Selected median | Median paired speed ratio | Wins |
|---|---:|---:|---:|---:|
| Training | 212.15 ms | 156.96 ms | 1.347× | 10/10 |
| Confirmation | 102.74 ms | 70.05 ms | 1.469× | 10/10 |
| Full | 576.27 ms | 438.85 ms | 1.317× | 12/12 |

## Method

The private Mac suite checkout at 9d0b048 supplies the allocation program, workload definitions and System allocator wrapper. Rust 1.100.1 built both variants in release mode. The application feature `reuse` enables Zuse 2715a6f with `zsystem`. It reuses a pair of strings with a 4 KiB retention limit per string, writes numeric suffixes with `zuse::itoa::push`, and updates repeated word counts with `zuse::zsystem::increment`. The baseline formats temporary strings, uppercases each field, joins the fields and allocates an owned key on every lookup. Both variants run the same allocation churn, trees and cross-thread message workload.

The selector screened on `--train` and confirmed on `--ir`. The final measurement ran the selected and baseline binaries directly with no arguments. Each process ran once for warmup, followed by 12 alternating pairs. Elapsed time includes startup. Ratios are medians of paired speedups and can differ from ratios of the two median times. Every full output matched the archived Linux checksum. The string workload also matched on 128 seeds at seven sizes each, including zero. This does not establish performance on other platforms or workloads.

Run `python3 report.py` to check the [selection records](results.json) and [full timings](full.json). The [public example](../) exercises the same package APIs on a separate input.
