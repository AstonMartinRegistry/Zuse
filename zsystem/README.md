![Systems](../art/systems.svg)

# zsystem · Reusable buffers and key counts

**Zuse** · Zuse supplies this implementation. Compare it against the named baseline on your inputs. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **1.329× full allocation, 3.354–3.371× record reuse**

**Cargo feature**　 /　 [Source](../src/zsystem.rs)　 /　 [Runnable comparison](../docs/samples/record-reuse/)

**When to use it**

Reuse field buffers and count recurring keys when formatting many short records.

## Pick the smallest change

| API | What it does | Check first |
|---|---|---|
| `ResponseBuffer` | Clears and refills byte storage between responses | Finish consuming each response before the next write. |
| `RecordBuffers` | Keeps the original string and uppercases space-separated fields joined by commas | Only literal spaces separate fields. Empty fields stay empty. This does not escape CSV. |
| `increment` | Looks up a borrowed string and allocates only for a new key | Counts are u32. Handle overflow and bound the number of distinct keys. |

For a sibling checkout, add the following line under `[dependencies]` in your Cargo.toml.

```toml
zuse = { path = "../Zuse", features = ["zsystem"] }
```

```rust
use zuse::zsystem::ResponseBuffer;
let mut scratch = ResponseBuffer::new(4096);
let response = scratch.write(|out| out.extend_from_slice(b"ready"));
assert_eq!(response, b"ready");
```

The retention limit applies to each buffer at the start of the next write. A single record can still grow beyond that limit. Clearing keeps the allocation and does not erase secrets. The global allocator stays unchanged.

## Measurements

The [full allocation benchmark](../docs/samples/record-reuse/alloc/) ran 1.317× as fast as stock Rust on Apple Silicon. A [separate formatter](../docs/samples/record-reuse/) measured 3.27–3.35× against fresh strings, temporary formatting and owned keys. Both comparisons include direct integer formatting. Neither isolates the byte buffer API.
