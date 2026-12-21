# UTF-8 validity for independent byte fields

ARM64 macOS, rustc 1.100.1 with NEON, Cargo release defaults. Reproduce with the sample lists in Zuse f65b0def8f9a4d0f4ec9440bd16c8118e246d07f.

```sh
D="../globs"
cargo build --release --locked -j 1
target/release/hunt-valid 1 "$D/paths.txt" > new1.csv
target/release/hunt-valid 2 "$D/held.txt" > new2.csv
python3 report.py new1.csv new2.csv
```

The original first.csv and second.csv use different phrases and different sets of sample byte fields. The two final cases use 400 repository paths and 91 held-out crate paths, then their final components including duplicates. These names stand in for bytes received from a parser. If values already have type &str, skip validation. No filesystem operations are timed. The test does not describe OS filename encoding.

Each case validates a warm batch repeatedly, rotating and reversing the five implementations over 20 recorded rounds after one warmup. Each timed field is a separate Vec and the validator receives a black-boxed byte slice and returns one black-boxed bool. Paired median ratios divide control nanoseconds by smoothutf8 nanoseconds. The report also counts rounds won against all four controls. Default compiler settings, no CPU pinning or application throughput measurement.

The ASCII and multibyte cases use 256 fields per size. Unicode phrases are truncated on character boundaries then padded with ASCII. Blends start with ASCII and replace every thirteenth field with a multibyte field, then insert an invalid byte every 37 fields, including the first. Preflight compares each field against Rust plus all zero-, one- and two-byte inputs and truncated, malformed and valid sequences at prefixes 0 to 130 and offsets 0 to 7. The compat checks compare success values or both error details.

| Sample | smooth / std | smooth / compat | smooth / basic | smooth / ASCII guard | Wins against all |
|---|---:|---:|---:|---:|---:|
| Paths | 3.020× | 2.943× | 2.994× | 1.385× | 15/20 |
| Final components | 3.461× | 3.410× | 3.517× | 1.208× | 20/20 |
| Held paths | 2.526× | 2.514× | 2.504× | 1.271× | 19/20 |
| Held final components | 3.275× | 3.274× | 3.252× | 1.280× | 18/20 |

Use these results only for validity checks. smoothutf8::verify returns bool and simdutf8::basic lacks error locations. Keep std or compat for diagnostics. The ASCII guard uses is_ascii() || std::str::from_utf8(bytes).is_ok(). That guard beat smoothutf8 on 8 and 16 byte ASCII. On 32-byte Unicode fields smoothutf8 reached 2.55× compat, then fell to 0.49–0.51× at 64 bytes and 0.26× at 4096. Recheck the actual size and content distribution before changing dependencies.

## Source checks

Cargo.lock pins smoothutf8 0.2.3 and simdutf8 0.1.5 with registry checksums, no transitive dependencies, procedural macros or build scripts. Reviewed the published manifest, public API, dispatch and relevant ASCII and multibyte paths. No caller unsafe or padded buffer API is used. Both crates contain internal unsafe code. The smoothutf8 NEON ASCII skip is outside its author's Verus proof and the verification tooling was not run here. The default smoothutf8 build leaves its optional simdutf8 delegation disabled. On this target simdutf8 0.1.5 falls back for slices shorter than 64 bytes. This is screening, not a full independent safety audit.

- [smoothutf8 source](https://docs.rs/crate/smoothutf8/0.2.3/source/src/)
- [simdutf8 ARM64 dispatch](https://docs.rs/crate/simdutf8/0.1.5/source/src/implementation/aarch64/mod.rs)

## Separate build

[Repeat on the held-out list](confirm.csv) used the second command in a new build on the same Mac. The ratio vs compat was 2.50× on paths and 3.28× on filenames. At 64 bytes of multilingual data the ratio fell to 0.51×. This is a boolean validity check. Keep the existing API when the caller needs a string or error position.
