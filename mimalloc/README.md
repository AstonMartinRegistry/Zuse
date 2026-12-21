![Systems](../art/systems.svg)

# mimalloc · Response buffer allocation

**Third-party** · Zuse benchmarks this independently maintained dependency. [Attribution](../NOTICE.md)

[Latest review](../docs/samples/selected-six-7229113/#component-measurements) · **3.74× on warm file serving**

**Third-party crate**　 /　 [Rust bindings](https://github.com/purpleprotocol/mimalloc_rust)　 /　 [Setup and measurements](../docs/CHOICES.md#memory-allocation)

Original study · **3.52×** on one Linux file-serving simulation with 24 queued responses. Median warm time fell from 35.43 ms with Rust System to 10.06 ms with mimalloc 0.1.52. A separate four-buffer test was nearly tied at 2.19 ms and 2.16 ms respectively.

**When to use it**

Test mimalloc when large response buffers are allocated and freed frequently. Check peak memory as well as latency.

The simulation used repeated local reads, CRC checks and a warm file cache. In a broader comparison, mimalloc used over 25% more peak resident memory than System in 36 of 54 configurations. Test your own traffic, including bursts and buffer reuse.

Zuse does not install an allocator. A global allocator affects the entire process. Get approval before changing it, and keep the choice in the application.
