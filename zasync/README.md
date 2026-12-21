![Systems](../art/systems.svg)

# zasync · Async responsiveness

**Application diff**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**15.37 → 1.04 ms p99** · Baseline — Inline CPU work on one Tokio event loop, eight streams.

**When to use it**

Move CPU work to a bounded worker when it stalls the Tokio event loop and tail latency matters more than peak throughput.

The Tokio prototype hands CPU-heavy handlers to one bounded Rayon worker. A permit covers execution and one additional request can wait in the worker queue.

On an eight-stream loopback test, health-check p99 fell from 15.37 to 1.04 ms while throughput fell 2.2%. The illustrative diff needs Rayon and application-specific admission control. Bound incoming work and cancellation separately.

```text
░░▒▒▓▓██    ZASYNC
```
