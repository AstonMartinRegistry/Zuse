![Build](../art/build.svg)

# zbuild · Build profiles

**Cargo** · Cargo and rustc supply ThinLTO. Zuse benchmarks and selects configurations. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **1.220×**

**Cargo tool**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**1.225×** · Original study baseline — Cargo release defaults, nom_parse.

**When to use it**

Try ThinLTO when parsing dominates CPU time and longer release builds are acceptable.

Compare the current release profile with single-unit, thin and fat LTO builds. Use the tuner on a real job, then check the recommendation against an independent input.

The 24-program matrix uses eight samples per mode and input. Run `python3 scripts/profiles.py` from the root to regenerate the CSV. Inspect [the parser report](parser.json) for raw pairs. For fast edits try `cargo --config profiles/iterate.toml build --profile iterate`. The [balanced profile](../profiles/balanced.toml) keeps local LTO available. Only benchmark shipping settings for release claims.


### Clean development builds in CI

[clean-ci.toml](clean-ci.toml) keeps application line tables, removes dependency debug information and disables incremental compilation. Try `cargo --config /absolute/path/to/clean-ci.toml build --lib --locked` with a fresh target directory and compare against a fresh standard development build. Keep the usual profile for interactive debugging and repeated local changes.

The [12 build pairs](../docs/samples/clean-ci.csv) used unmodified registry dependencies and empty target directories on Linux. Each pair built the library offline with two Cargo jobs. Both build orders ran on each project. All 24 resulting builds passed the corresponding fixture checks.

| Clean development build | Shared worker, four pairs | Reserved physical core, two pairs |
|:--|--:|--:|
| OCI-spec 0.10.0 | 6.7% less time, 3/4 wins | 11.2% less time, 2/2 wins |
| lsp-types 0.97.0 | 10.4% less time, 4/4 wins | 9.6% less time, 2/2 wins |

Each percentage compares mean wall time with and without the profile. Other work shared CPU time in the first series, including one OCI build that took 4.7% longer with the profile. In the second series, only the two sibling threads of one physical core were reserved. The profile trades dependency debugging information and incremental compilation for shorter clean builds. Runtime performance was outside this test.
