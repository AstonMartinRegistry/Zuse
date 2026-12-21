![Algorithms](../art/algorithms.svg)

# zio · Resumable byte lines

**Zuse** · Zuse supplies this implementation. Compare it against the named baseline on your inputs. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **1.952×**

**Standalone crate**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**2.00×** · Original study baseline — Rust BufRead::read_until, five warm files.

**When to use it**

Read lines with a known size limit when a record can span buffers or a read can block partway through.

Against bstr the gain was only 4.5%.

Visit byte records with a configurable payload bound while retaining unfinished lines across WouldBlock.

Check the precise record and callback behavior below. The component includes exhaustive small-input tests.

# Bounded byte lines

An experimental component for processing records in a synchronous Rust `BufRead` reader. Lines terminated within one input buffer borrow that buffer. Fragments spanning reads and the final unterminated line use reusable storage. All implementation code is safe Rust.

```rust
use zuse_byte_lines::{ByteLines, VisitError};

let mut lines = ByteLines::new(&b"abc\r\ntoolong\nok"[..], 3);
let mut seen = Vec::new();
let mut collect = |s: &[u8]| { seen.push(s.to_vec()); Ok(()) };
assert!(matches!(lines.visit(&mut collect), Err(VisitError::TooLong { limit: 3 })));
lines.visit(&mut collect)?;
assert_eq!(seen, [b"abc".to_vec(), b"ok".to_vec()]);
# Ok::<(), VisitError>(())
```

## Record and memory limits

The limit counts payload bytes, including arbitrary binary bytes. LF terminates a line. Strip exactly one CR when it immediately precedes LF. A bare CR counts, including at EOF. Empty lines are delivered, an empty file yields none, and a final LF does not create a phantom record. A final unterminated record is delivered once. The callback can validate UTF-8 if needed.

The visitor stores at most the configured number of payload bytes plus one pending CR. It requests bounded scratch capacity lazily and retains it across calls. Allocator rounding, the reader's own buffer and memory kept by the callback are separate. Never set an untrusted input's limit from a value supplied by that input. Use a nonempty reader buffer. The scanner treats an empty buffer from the reader as EOF.

## Recovery

- A too-long line raises one `TooLong` error without delivering a partial line. A later visit skips any remaining bytes through LF or EOF. The limit bounds memory. Draining can still require arbitrary time, so close the input instead when continuing would be inappropriate.
- The scanner retries `Interrupted`. For `Read(WouldBlock)`, keep the same instance, wait for input readiness and visit again. Other reader errors and allocation failures are returned to the caller.
- On `Callback` error the failing line is consumed. Output already written is not rolled back. For resumable output, keep your own pending write state. Discard the scanner if a callback panics.
- `VisitError` converts to `std::io::Error` for callers that stop on any failure. Match the typed error to distinguish the failure source before conversion when retrying.

Run `cargo test` for unit, consumer and documentation examples. The only runtime dependency is memchr.

