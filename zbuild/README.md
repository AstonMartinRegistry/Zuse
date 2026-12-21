![Build](../art/build.svg)

# zbuild · Build profiles

**Cargo tool**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.225×** · Baseline — Cargo release defaults, nom_parse.

**Real-world example**

A nightly import parses millions of log lines. Try thin LTO if parsing dominates the job.

Try thin LTO for CPU-bound parsers.

Compare the current release profile with single-unit, thin and fat LTO builds. Use the tuner on a real job, then check the recommendation against an independent input.

The 24-program matrix uses eight samples per mode and input. Run `python3 scripts/profiles.py` from the root to regenerate the CSV. Inspect [the parser report](parser.json) for raw pairs. For fast edits try `cargo --config profiles/iterate.toml build --profile iterate`. The [balanced profile](../profiles/balanced.toml) keeps local LTO available. Only benchmark shipping settings for release claims.


### Clean development builds in CI

[clean-ci.toml](clean-ci.toml) keeps application line tables, removes dependency debug information and disables incremental compilation. Try `cargo --config /absolute/path/to/clean-ci.toml build --lib --locked` with a fresh target directory and compare against a fresh standard development build. Keep the usual profile for interactive debugging and repeated local changes. See [measurements and limits](../zmacro/README.md#clean-builds-on-linux).
