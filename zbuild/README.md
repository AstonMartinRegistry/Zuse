![Build](../art/build.svg)

# zbuild · Build profiles

**Cargo tool**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.225×** · Baseline — Default Cargo release, nom_parse.

Try thin LTO when parsing takes most of the runtime.

Compare the current release profile with single-unit, thin and fat LTO builds. Use the tuner on a real job, then check the recommendation against an independent input.

The 24-program matrix uses eight samples per mode and input. Run `python3 scripts/profiles.py` from the root to regenerate the CSV. Inspect [the parser report](parser.json) for raw pairs. For fast edits try `cargo --config profiles/iterate.toml build --profile iterate`. The [balanced profile](../profiles/balanced.toml) keeps local LTO available. Only benchmark shipping settings for release claims.

