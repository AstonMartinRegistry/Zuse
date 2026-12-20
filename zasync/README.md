![Systems](../art/systems.svg)

# zasync · Async responsiveness

**Application diff**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**15.37 → 1.04 ms p99** · Baseline — Inline CPU work on one Tokio event loop, eight streams.

**Real-world example**

A large report stalls a service’s health checks. Move the calculation to a bounded worker and monitor throughput.

Offload CPU work when health checks stall. Throughput fell 2.2%.

The Tokio prototype hands CPU-heavy handlers to one bounded Rayon worker. A permit covers execution and one additional request can wait in the worker queue.

On an eight-stream loopback test, health-check p99 fell from 15.37 to 1.04 ms while throughput fell 2.2%. The illustrative diff needs Rayon and application-specific admission control. Bound incoming work and cancellation separately.

```text
░░▒▒▓▓██    ZASYNC
```
