# Zuse 0.1.0-alpha.3 · Source preview

Use the complete Git checkout. The root package depends on local crates and has registry publication disabled. The [MIT License](../LICENSE) covers Zuse’s original code and documentation. Review the [separate terms and upstream notices](../NOTICE.md) before redistribution.

## Start with your workload

- **Developers** can [run the demo](USAGE.md#run-the-demo) or [choose an operation](ROUTER.md). Use the smallest feature that passes your application's tests.
- **Agents** should follow [OPTIMIZE.md](../OPTIMIZE.md). Scan first, measure a baseline and confirm improvements on a separate input. Keep the existing implementation when a result is inconclusive.
- **Maintainers** can [verify the checkout](VERIFY.md) and review the [benchmark records](samples/selected-six-7229113/). The scanner reads project files locally. Running tests and tuning executes project code.

## Changes in this preview

The scanner supports operation filters and compact summaries. The build-time selector confirms a candidate before selecting it. The source bundle includes the local map, byte-line and JSON backends. The optional [zsystem](../zsystem/) feature supports record reuse and repeated key counts. The [six-program comparison](samples/selected-six-7229113/) includes updated selector decisions and hashes.

## Limits

- Prefer shifts and masks for Morton encoding until target-specific tests justify the table. Check latency and throughput together when changing HTTP handlers.
- Keep the experimental allocator outside production deployments. The [allocator notes](../zalloc/) document the fork issue. The root crate never installs a global allocator.
- Test tokenizer punctuation and offsets against your current model. Keep stock serde_json on integer-heavy input unless measurements justify changing it.
- A full application benchmark requires private fixtures. The repository includes saved results and validation scripts. The performance review identifies measurements made with previously compiled binaries.
