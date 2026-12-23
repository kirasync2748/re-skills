---
name: static-control-flow-map
description: "Use when the user wants to map function boundaries, call graphs, basic blocks, branches, and entry-to-sink paths from disassembly."
---

# Static Control Flow Map

## Overview

Turns flat disassembly into a clear call tree and basic-block map starting from entry points, exported handlers, or string/API cross-references so complex logic is readable at a glance.

**Tools:** `Ghidra`, `rizin`, `objdump`, `llvm-objdump`

**Not for:** Flattened obfuscation recovery (use `obfuscation-cff-classifier`) or struct layout work (use `abi-struct-reconstructor`).

## Workflow

1. Record the binary `SHA-256`, architecture, base address, and anchor entry point (`_start`, `main`, `DllMain`, or target export).
2. Enumerate direct calls, tail calls (`jmp` to another function entry), and basic-block branch conditions (`je`/`jne`, `b.eq`/`cbz`).
3. Trace callers and callees from the anchor up to depth 3–4, noting loops, error exits, and indirect call sites (`call reg`, `blr`).
4. Separate verified library/runtime helpers from application functions and annotate every inferred function name as `Inferred`.
5. Output a concise call graph (ASCII tree or Mermaid) plus a function summary table with exact virtual addresses.

## Output Format

````markdown
# Control Flow Map: <target>

## Context
- **SHA-256:** `<hash>`
- **Arch / Base:** `<arch>` · `0x<base>`
- **Anchor:** `0x<addr>` (`<symbol or Inferred name>`)

## Call Graph
```mermaid
flowchart TD
    A["0x<entry> (main)"] --> B["0x<addr> (parse_cfg - Inferred)"]
    B --> C["0x<addr> (dispatch)"]
```

## Key Functions
| Address | Name | Role / Branches | Status |
| --- | --- | --- | --- |
| `0x<addr>` | `<name>` | `<summary>` | Verified / `Inferred` |
````

## Common Pitfalls

- Do not miss tail-call optimizations where a compiler replaces `call + ret` with an unconditional `jmp`.
- Do not miss noreturn helpers (`exit`, `abort`, `__stack_chk_fail`) that distort basic-block recovery.
- Do not assume a linear sweep disassembler separated inline jump tables or literal pools from instructions.
- Do not label indirect calls as dead paths; record them for `indirect-call-table-audit`.
