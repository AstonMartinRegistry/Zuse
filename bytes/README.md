![Systems](../art/systems.svg)

# bytes · Buffer preallocation for fragmented reads

**Third-party** · The bytes crate provides BytesMut. The change is a capacity setting. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **2.91–3.14×**

**Third-party crate**　 /　 [Measurements](../docs/CHOICES.md#fragmented-network-reads)　 /　 [Bounded reader](../zio/fragmented.rs)

Original study · **2.91–3.15×** the throughput of starting with an empty `BytesMut` buffer in bytes 1.12.2. Four local file workloads used length-prefixed messages, fragments of 1–57 bytes and a 32-message queue.

**When to use it**

Preallocate a BytesMut buffer when messages arrive in small fragments and the buffer repeatedly grows.

Try `BytesMut::with_capacity(4096)` on the first nonempty read. Extract complete messages with `split_to` and `freeze`. If busy connections already start with 8 KiB, keep that setting unless your own measurements favor a change. It was slightly faster in these tests.

The speedup measures the allocation strategy. The separate [blocking reader example](../zio/fragmented.rs) demonstrates bounded framing and treats `WouldBlock` as terminal. For newline-delimited records that must resume after `WouldBlock`, see [zio](../zio/).
