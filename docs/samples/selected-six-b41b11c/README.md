# Build-time selection across six Rust programs

**1.4946× stock Rust by elapsed time**, or 33.1% less time on a geometric-mean basis. The [earlier result](../routed-six-b511b27/) was 1.4761×. The same recipe reached 1.4735× in this run. The selector beat that concurrent control by **1.44%** with a paired 95% interval of 1.27–1.62%.

| Workload | Prior recipe rerun | Build-time selection | Selected path |
|---|---:|---:|---|
| Allocation | 1.355× | 1.503× | Reuse buffers, format integers directly and avoid duplicate key allocations |
| Ray queries | 1.163× | 1.167× | Unchanged |
| Classic Rust | 1.458× | 1.453× | Existing Zuse top-100 selection |
| Generics | 1.154× | 1.151× | Unchanged |
| Huffman | 1.114× | 1.100× | Single histogram |
| HTTP | 3.465× | 3.457× | In-place percentile selection |
| **Elapsed geometric mean** | **1.4735×** | **1.4946×** | |
| **Cycle geometric mean** | **1.5905×** | **1.6309×** | |

## What produced the gain

The new allocation option won every screening and confirmation pair. On the full workload, the selected binary improved throughput by 10.87% over the prior recipe. Both string alternatives also matched the original checksums on 896 additional cases each, covering seven input sizes and 128 seeds.

Compiling the earlier alternatives directly without the new allocation code reached 1.4746×, within noise of the prior recipe. Adding the allocation change to those direct alternatives reached **1.4997×**, the fastest measured configuration. It beat the automatic selection by about 0.34%. The 3% screening threshold kept the original Huffman and HTTP paths despite small, consistent wins for the alternatives. These results support the allocation change on this workload. They do not establish a general speedup from selection alone.

Four optimized builds passed 106 tests each. All 432 timed results matched the original checksums. Ray queries and generics show timing variation on identical optimized executables. The six applications and candidate adaptations are private research code. The allocation prototype was subsequently adapted into the [optional zsystem feature](../record-reuse/). This historical run used the earlier 3% selector rule.

[Methods](METHODS.md) · [Detailed results](results.txt) · [Timing records](ec2/) · [Analysis](report.py)
