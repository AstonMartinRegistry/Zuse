# API timing samples

[Results and methodology](../../../COVERAGE.md) · [Calculate medians](../../../../scripts/coverage.py)

Each pair covers the same workload and method combinations. Input preparation and file reads took place outside the timer. All methods were checked against a reference result. The OUI and MA-M registries contain 32,530 and 4,390 CSV data records. Line-oriented workloads include headers. The two loopback traces each contain 24,576 requests.

| Program | Workloads | Runs |
|:--|:--|:--|
| text8 | Search, integer formatting and report writing | [Forward](text8-forward.csv) · [Reverse](text8-reverse.csv) |
| order8 | Ordered pages, rank selection and full sorts with a key callback | [Forward](order8-forward.csv) · [Reverse](order8-reverse.csv) |
| radix8 | Full stable sorts with inlined keys, radix and counting controls | [Forward](radix8-forward.csv) · [Reverse](radix8-reverse.csv) |
| owned8 | Sorting records with owned vendor names | [Forward](owned8-forward.csv) · [Reverse](owned8-reverse.csv) |
| indirect8 | Permuting owned records by sorted key and index | [Forward](indirect8-forward.csv) · [Reverse](indirect8-reverse.csv) |
| map8 | String keys and aggregation | [Forward](map8-forward.csv) · [Reverse](map8-reverse.csv) |
| io8 | Byte lines across different buffers and read stalls | [Forward](io8-forward.csv) · [Reverse](io8-reverse.csv) |
| pipeline8 | Read, locate a match and report its position | [Forward](pipeline8-forward.csv) · [Reverse](pipeline8-reverse.csv) |
| huff8 | Huffman encoding, decoding, setup and round trips | [Forward](huff8-forward.csv) · [Reverse](huff8-reverse.csv) |
| ray8 | Ray queries and acceleration structures | [Forward](ray8-forward.csv) · [Reverse](ray8-reverse.csv) |
| aux8 | Scene layouts, histograms and codebooks | [Forward](aux8-forward.csv) · [Reverse](aux8-reverse.csv) |
| misc8 | Fragmented frames, allocator size classes and rank references | [Forward](misc8-forward.csv) · [Reverse](misc8-reverse.csv) |

Columns are workload, method, rotation and elapsed nanoseconds. Rank positions in misc8 use the length times the percentile rounded down. The order8 positions use one less than the length before multiplication. Use within-program comparisons.
