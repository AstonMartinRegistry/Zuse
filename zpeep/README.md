![Systems](../art/systems.svg)

# zpeep · LLVM comparisons

**Compiler experiment**　 /　 [Index](../docs/INDEX.md)　 /　 [Verification](../docs/VERIFY.md)

**No verified gain** · Baseline — Stock LLVM optimization pipeline.

**When to use it**

Limit this pass to isolated compiler experiments on repeated comparisons. Keep it disabled in production.

The select pass failed LLVM 23.1.5 verification on a vector comparison. It produced a scalar Boolean where a vector was required. Leave this experiment disabled.

These LLVM pass sources explore comparisons folded through phi nodes and select instructions. The files need a matching LLVM development build.

Compare identical bitcode, machine instructions, binary size and workload timings. The root Cargo package never loads plugins.

```text
░░▒▒▓▓██    ZPEEP
```
