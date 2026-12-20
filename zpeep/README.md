![Systems](../art/systems.svg)

# zpeep · LLVM comparisons

**Compiler experiment**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**Near parity** · Baseline — Original LLVM pipeline.

Use for compiler experiments on comparison-heavy code.

These LLVM pass sources explore comparisons folded through phi nodes and select instructions. The files need a matching LLVM development build.

Compare identical bitcode, machine instructions, binary size and workload timings. The root Cargo package never loads plugins. The broader pipeline experiment was near parity and is not a default recommendation.

```text
░░▒▒▓▓██    ZPEEP
```
