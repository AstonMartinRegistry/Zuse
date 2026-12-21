# Repeated keys and byte lines

Apple Silicon, Rust 1.100.1, Cargo release defaults, Zuse revision f5a22f8. Run `python3 report.py` here to print median paired time ratios and win counts. A ratio above one favors the named target. Each range spans two runs. The machine was unpinned.

## Repeated keys

[Map benchmark](../maps/src/main.rs) · [Run 1](map1.csv) · [Run 2](map2.csv)

Each run counted 65,536 shuffled strings in preallocated owned maps with the same RandomState, rotating order over 24 measured rounds per key count. Timings include construction and exclude validation and drop. All counts matched.

With 128 or 4,096 distinct keys, hashbrown 0.17.2 entry_ref reached **2.42–3.10×** vs allocating a String for every standard entry call. For all unique keys the range fell to 1.14–1.18×.

[Four-way control](four.rs) · [Run 1](four3.csv) · [Run 2](four4.csv)

For this separate check replace the map benchmark's src/main.rs with four.rs in a disposable checkout. Build both versions with cargo build --release --locked in the maps directory. The added probe uses standard get_mut and inserts only on a miss. With 128 or 4,096 keys, hashbrown reached 0.98–1.08× vs that probe. Avoid assuming a crate change alone produces the headline gain.

## Byte lines

[Reader benchmark](../readers/) · [Run 1](read1.csv) · [Run 2](read2.csv)

Run sh run.sh in the readers directory at the tested revision to use the same README input. Each run pools 24 paired rounds on each of five warm files. With 64 KiB buffers, zio reached **1.98–2.03×** vs read_until (240/240 wins) and **1.06×** vs bstr 1.14.0 (193/240 wins). All records fit and output bytes matched. Disk I/O, interrupted reads and oversized records were outside the timing.
