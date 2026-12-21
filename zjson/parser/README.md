# Zuse JSON parser backend

This internal, unpublished dependency implements the optional `zjson-parse` feature. Use [the Zuse API](../#typed-json-parsing) in applications.

The Rust sources and build script come from [serde_json 1.0.157](https://github.com/serde-rs/json/tree/fb0e0849a5f39efdf2847519d762fd130ec9f290), distributed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Only `src/read.rs` differs from the published sources. Zuse applies [the string scanner](../strings.patch) followed by [two inlining hints](../inline.patch). The local manifest renames the package, disables publication and omits upstream test and documentation configuration.

Run `bash scripts/check-typed-json.sh` from the Zuse checkout to compare the bundled source, build script and licenses against a freshly patched, checksum-verified upstream archive. Update both patches, the pinned source hashes and the backend together. Repeat the upstream suite, differential checks, safety review and application benchmarks before changing the pin.
