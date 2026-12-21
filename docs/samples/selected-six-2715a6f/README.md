# Six Rust applications with packaged zsystem

The updated selector reached **1.49386× stock Rust** across the six programs, or 33.1% less elapsed time on a geometric-mean basis. Its paired 95% bootstrap interval was 1.48838–1.49892×. The automatic result fell 0.41% short of the 1.50× target.

| Application | Existing Zuse | Manual combination | Automatic selection |
|---|---:|---:|---:|
| Allocation | 1.301× | 1.483× | 1.491× |
| Ray queries | 1.168× | 1.169× | 1.168× |
| Classic Rust | 1.457× | 1.460× | 1.456× |
| Generics | 1.144× | 1.141× | 1.147× |
| Huffman | 1.092× | 1.111× | 1.097× |
| HTTP | 3.495× | 3.485× | 3.484× |
| **Geometric mean by elapsed time** | **1.45945×** | **1.49532×** | **1.49386×** |
| **Geometric mean by CPU cycles** | **1.56771×** | **1.63205×** | **1.62660×** |

All columns compare with the same stock release. Automatic selection beat the existing Zuse configuration by 2.36% overall. The manual combination led automatic selection by 0.10%. That difference was within timing variation, with a paired automatic-to-manual ratio interval of 0.99593–1.00236×.

## What changed

- [Packaged record reuse](../record-reuse/) won 10/10 screening pairs and 10/10 confirmation pairs. Full allocation time fell from 298.04 ms with existing Zuse to 259.96 ms with automatic selection. The stock median was 387.66 ms.
- Classic Rust won only 2/10 screening pairs with the alternative. Huffman and HTTP gained 1.02% and 0.71% in screening but won only 7/10 and 8/10 pairs. The selector required nine wins for small gains and kept the existing implementations.
- Ray queries and generics had no compatible alternative. Those programs and the two allocation columns using packaged reuse illustrate timing variation across repeated runs of identical binaries.

The [earlier prototype](../selected-six-b41b11c/) reached 1.49461× automatically. The same paths won selection in both experiments. These measurements do not establish a gain from relaxing the selector threshold.

All four optimized builds passed 106 tests each. All 432 final measurements matched the archived checksums. The analysis verifies each selected binary against the corresponding implementation hash.

[Methods](METHODS.md) · [Results and intervals](results.txt) · [Raw measurements](ec2/) · [Analysis](report.py)
