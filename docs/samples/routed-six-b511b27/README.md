# Runtime routing on six Rust applications

**Keep the existing Zuse defaults for this suite.** Runtime routing reached 1.447× stock Rust by elapsed time. Turning routing off in the same binary reached 1.460×. The routed-to-disabled speed ratio was 0.9910× with a paired 95% bootstrap interval of 0.9889–0.9929×.

| Elapsed speedup | Stock | Hand-tuned | Zuse off | Zuse routed | Direct alternatives |
|---|---:|---:|---:|---:|---:|
| Allocation | 1× | 1.295× | 1.294× | 1.313× | 1.357× |
| Ray queries | 1× | 1.160× | 1.163× | 1.164× | 1.163× |
| Classic Rust | 1× | 1.458× | 1.457× | 1.439× | 1.459× |
| Generics | 1× | 1.145× | 1.147× | 1.144× | 1.146× |
| Huffman | 1× | 1.104× | 1.103× | 1.044× | 1.114× |
| HTTP | 1× | 2.166× | 3.502× | 3.504× | 3.520× |
| **Geometric mean** | **1×** | **1.348×** | **1.460×** | **1.447×** | **1.476×** |
| **Geometric mean by CPU cycles** | **1×** | **1.428×** | **1.569×** | **1.555×** | **1.594×** |

The independently compiled Zuse control without adapters reached 1.461× by elapsed time. Direct alternatives bypassed calibration and gained 1.07% over the same binary with routing off. These are experimental adapters. A single fixed suite cannot establish which choices generalize.

## Where the time went

- The fused ASCII path won all 12 allocation decisions. Routing improved overall allocation throughput by 1.44%. Calling the alternative directly improved it by 4.87%.
- Huffman spent a median 23.4 ms on two histogram decisions per process. Routing lost all 12 paired rounds. The direct four-table implementation gained 1.03% over the disabled mode.
- Classic Rust spent 7.2 ms per run deciding to keep the existing top-100 selection. HTTP also kept the original path in every round and finished near parity.
- Ray queries and generics ran identical code in all Zuse modes. Small timing differences reflect variation.

All 432 timed results matched the original checksums. The next experiment should test simple input guards for the ASCII path and reuse calibration across batches for longer jobs. Neither is a verified general default.

[Methods and limitations](METHODS.md) · [Detailed results](results.txt) · [Raw data](ec2/) · [Analysis](report.py)
