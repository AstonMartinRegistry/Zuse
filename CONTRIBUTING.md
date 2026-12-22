# Contributing to Zuse

You can [report an issue](https://github.com/bleuclid/zuse/issues/new) or fork the repository and open a pull request against `main`. Documentation fixes, failing examples and measurements of slowdowns are welcome.

For a bug, include the smallest example you can share, the expected and actual results, your Rust version, platform and enabled features. Use synthetic inputs if the original data is private.

## Before opening a pull request

1. Make one focused change on a branch in your fork. Explain which workload it affects.
2. Test the affected code. For the Rust library, run `cargo test --locked --release --all-features`. For documentation or catalog changes, stage any new files and run `python3 -B scripts/audit.py`. See [verification](docs/VERIFY.md) for the full checks.
3. Describe what you tested and any remaining limitations. Small documentation fixes need no benchmark.

## Performance changes

Compare against a released crate or standard Rust implementation with the same behavior. Verify outputs before timing. Include the CPU, toolchain, build flags, input sizes, commands and paired timings. Confirm the result on a separate input and report any regressions or memory costs. Credit upstream work and distinguish it from your changes.

Keep private inputs, credentials and build artifacts out of commits. Submit only work you have permission to contribute under the [applicable terms](NOTICE.md).
