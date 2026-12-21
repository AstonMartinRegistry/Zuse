![Systems](../art/systems.svg)

# zasync · Async responsiveness

**Zuse integration** · Application diff · Uses Tokio and Rayon.

**14.07 → 1.26 ms p99** · Inline CPU work on one Tokio event loop, eight streams

**When to use it**

Use a bounded worker when CPU work stalls a Tokio event loop. Throughput fell 1.63% in this test.

The Tokio prototype hands CPU-heavy handlers to one bounded Rayon worker. A permit covers execution and one additional request can wait in the worker queue.

The diff needs Rayon and application-specific admission control. Bound incoming work and cancellation separately.

```text
░░▒▒▓▓██    ZASYNC
```

[Benchmark details](../docs/samples/selected-six-7229113/#component-measurements)
