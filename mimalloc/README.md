![Systems](../art/systems.svg)

# mimalloc · Response buffer allocation

**Third-party**

**3.74× on warm file serving** · Rust System vs mimalloc 0.1.52 on Linux, 30.02 → 8.03 ms

**When to use it**

Test mimalloc when large response buffers are allocated and freed frequently. Check peak memory as well as latency.

[Setup and memory measurements](../docs/CHOICES.md#memory-allocation)

A separate four-buffer test was nearly tied at 2.19 ms and 2.16 ms respectively.

The simulation used repeated local reads, CRC checks and a warm file cache. In a broader comparison, mimalloc used over 25% more peak resident memory than System in 36 of 54 configurations. Test your own traffic, including bursts and buffer reuse.

Zuse does not install an allocator. A global allocator affects the entire process. Get approval before changing it, and keep the choice in the application.

[Benchmark details](../docs/samples/selected-six-7229113/#component-measurements)
