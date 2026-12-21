# UTF-8 validation

Compare Rust str::from_utf8 with simdutf8 0.1.5 on ARM64 macOS, Rust 1.100.1, default release flags. Prefer the compat API when the error location matters. It reports valid_up_to and error_len using its own error type. The basic API omits these details and can scan the whole input even after a bad first byte.

Two runs of one executable validated three repository files at 8625107 plus generated inputs with different phrases. Each round times repeated validation of the same warm bytes. The 18 recorded rounds rotate through all six orders three times after a warmup. The ratios below are median paired standard time divided by compat time. File reads are excluded.

| Input | Run 1 | Run 2 |
|---|---:|---:|
| ztoken/LANGUAGES.md | 4.619× | 4.556× |
| docs/samples/coverage/compare.rs | 3.269× | 3.415× |
| docs/samples/pointers/plan-forward.txt | 3.239× | 3.215× |
| Mixed scripts, 64 KiB | 7.295× | 6.453× |
| Mixed scripts, 32 bytes | 0.970× | 0.971× |
| Invalid first and last bytes, 64 KiB | 0.506× | 0.494× |

Each input is checked against Rust before timing. Checks also cover all two-byte values and partial multibyte characters around buffer boundaries. The generated labels describe the source phrases. Short inputs truncate phrases at a valid boundary and pad with spaces. No streaming or application-level gains are implied.

[First run](run1.csv) · [Second run](run2.csv) · [Source](src/main.rs)

```sh
cargo run --release --locked -- 1 ../../../.. > new1.csv
cargo run --release --locked -- 2 ../../../.. > new2.csv
python3 report.py new1.csv new2.csv
```
