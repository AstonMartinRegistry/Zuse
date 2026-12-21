# Six-application routing comparison

The private Linux suite at dd940a5 ran on an EC2 c7i.4xlarge with the [previous build recipe](../refresh-b511b27/README.md#original-suite) and Zuse b511b27. These are benchmark builds with research compiler settings. The three fresh builds each passed 106 tests and six post-BOLT checksum checks.

| Label in records | Configuration |
|---|---|
| stock | Archived Rust System baseline |
| tuned | Hand-tuned Rust with optimized build settings |
| static | Independently compiled Zuse integration from the prior comparison, without adapters |
| disabled | Adapter binary with the original Zuse paths selected |
| routed | Same binary with runtime calibration and input checks |
| forced | Same binary using the alternative directly where eligible |

The last three modes use hard links with identical SHA-256 hashes. This holds compiler layout constant. The independently built static control shows what a user avoiding the adapters entirely would get.

## Decisions

The experiment uses the public Zuse Route::calibrate API with new benchmark-specific alternatives. It does not run the separate synthetic telemetry pipeline. Each decision compares two samples and can keep the original code if evidence is weak. Decisions are logged once per calibration. Counts describe plans, not individual calls.

- **Allocation** compares splitting, uppercasing and joining words with a fused ASCII loop. It trains once on two fixed example lines and checks actual lines for ASCII and length up to 128 bytes. Unicode keeps the original behavior.
- **Classic Rust** compares zsort page selection with partitioning an index vector and sorting the top 100 with tie breaking. Calibration uses two disjoint slices of up to 4,096 records at the point of selection.
- **Huffman** compares one frequency table with four interleaved tables and a reduction. Two plans distinguish adjacent byte repetition in a 256-byte prefix. Each uses two 16 KiB slices. All decoder variants still run.
- **HTTP** compares in-place median and p90 selection with zstats on batches of at least 512 prices. Two halves of the first eligible batch train a cached plan. Calibration copies the input for destructive selection, which can favor zstats relative to the actual in-place call.
- **Ray queries and generics** repeat the unchanged static binaries in all three modes. The workloads require all eight layouts and all 40 key types. They serve as noise controls.

Three parallel workers each ran two programs in sequence with fixed CPU pairs. Each program had one warmup per mode and 12 timed rounds with six rotated orders then six reversed rotations. Batch times include process startup, calibration and decision logging. HTTP measures 2,000 requests after 500 warmup requests, so initial setup can fall outside the timed window.

Run `python3 report.py` to check the [records](ec2/) against prior checksums and regenerate [results](results.txt). Each score uses the ratio of median times or cycles within each program, then the geometric mean across programs. Intervals resample paired rounds within programs 5,000 times. They describe timing variation on these binaries and inputs, excluding rebuild and hardware variation.
