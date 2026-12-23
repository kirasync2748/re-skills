---
name: obfuscation-cff-classifier
description: "Use when the user wants to classify control-flow flattening, opaque predicates, bogus branches, dead code, or MBA expressions inside functions."
---

# Obfuscation & CFF Classifier

## Overview

Measures and classifies compiler- or protector-inserted obfuscation inside specific functions—control-flow flattening (`CFF`), opaque predicates, bogus control flow, mixed Boolean-arithmetic (`MBA`), and API/string indirection—so analysts pick the right cleanup approach.

**Tools:** `Ghidra`, `rizin`, `objdump`, `angr` / `triton` (offline analysis only), `python3`

**Not for:** Bypassing commercial DRM/anti-cheat protections or running untrusted obfuscated samples on the host.

## Workflow

1. Record the `SHA-256`, target function VA, basic-block count, cyclomatic complexity, and edge ratio.
2. Check for **Control-Flow Flattening (CFF)**: a single hub dispatcher block comparing a state variable (`switch`/if-else chain) with all real blocks looping back into the dispatcher.
3. Check for **Opaque Predicates / Bogus CF**: always-true/false algebraic checks (e.g., `(x*(x+1)) % 2 == 0`), duplicated unreachable blocks, or redundant jumps.
4. Check for **MBA / Instruction Substitution**: unusually dense chains of `^`, `&`, `|`, `~`, `+`, `-` computing simple operations like `a + b` or `a ^ b`.
5. Document observed obfuscation family (`OLLVM`, `Tigress`, custom), identify the state variable register/stack slot, and map real vs dispatcher blocks without modifying the original binary.

## Output Format

```markdown
# Obfuscation Profile: <function @ 0xaddr>

## Metrics
- **SHA-256:** `<hash>`
- **Function Range:** `0x<start>`–`0x<end>`
- **Basic Blocks / Edges:** `<BBs>` / `<edges>`
- **Detected Techniques:** `<CFF / Opaque Predicates / MBA / Dead Code>` (`Verified` / `Inferred`)

## Structural Breakdown
| Component | Address / Slot | Pattern | Note |
| --- | --- | --- | --- |
| `State Var` | `[rbp-0x<off>]` / `<reg>` | `32-bit magic constants` | Updated before hub `jmp` |
| `Dispatcher` | `0x<addr>` | `cmp/je chain` | Fans out to `<N>` blocks |
| `Real Block` | `0x<addr>` | `<semantics>` | Next state: `0x<id>` |
```

## Common Pitfalls

- Do not mistake a legitimate parser or protocol `switch`-inside-`while` loop for OLLVM flattening; check whether normal sequential code was artificially shattered into state IDs.
- Do not assume every unreachable block is a bogus predicate; verify dead code isn't an exception handler or inline data.
- Do not skip testing hypothesized opaque predicates on boundary values (`0`, `-1`, `INT_MAX`, overflow cases).
- Do not label an entire binary obfuscated based on a single wrapper function or crypto routine.
