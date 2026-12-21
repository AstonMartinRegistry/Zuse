# Decimal integer output into a reused String

Mac ARM64, rustc 1.100.1, release defaults. Zuse sample commit 58117df6285c8b300eaa3bf76b10f2320e0c9b05. Each process reads 12 files in filename order (14,194 records) from one direction of the real API benchmark traces. Round IDs (column 3) and elapsed time samples (column 4) are measured separately. u64 widens the same u32 values without changing the decimal digits. These traces do not exercise large u64 values. Forward and reverse round IDs can repeat.

```sh
cargo build --release --locked
api="../../coverage/api"
for d in forward reverse; do target/release/hunt-numbers "$api" "$d" > "$d.csv"; done
python3 -B report.py
```

Each method appends decimal values followed by LF into one cleared String with enough capacity. Time includes scratch initialization, decimal formatting, appending, temporary allocations and checked UTF-8 conversion for lexical-write-integer. It excludes reading the files, preparing inputs, clearing, final buffer allocation and checking. Every output is compared byte for byte against standard formatting. Four warmups, 24 timed rounds per case with balanced order. Report lists median itoa microseconds, then median paired competitor time divided by itoa time and count of itoa wins for each competitor. Raw CSV times are nanoseconds per column. Byte-only output and separate owned strings per integer need different comparisons.
