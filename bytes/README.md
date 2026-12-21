![Systems](../art/systems.svg)

# bytes · Buffer preallocation for fragmented reads

**Third-party**

**2.91–3.14×** · bytes 1.12.2, initially empty BytesMut buffer

**When to use it**

Preallocate a BytesMut buffer when messages arrive in small fragments and the buffer repeatedly grows.

[Bounded reader example](../zio/fragmented.rs)

Four local file workloads used length-prefixed messages, fragments of 1–57 bytes and a 32-message queue.

Try `BytesMut::with_capacity(4096)` on the first nonempty read. Extract complete messages with `split_to` and `freeze`. If busy connections already start with 8 KiB, keep that setting unless your own measurements favor a change. It was slightly faster in these tests.

The speedup measures the allocation strategy. The separate [blocking reader example](../zio/fragmented.rs) demonstrates bounded framing and treats `WouldBlock` as terminal. For newline-delimited records that must resume after `WouldBlock`, see [zio](../zio/).

[Benchmark details](../docs/samples/selected-six-7229113/#component-measurements)
