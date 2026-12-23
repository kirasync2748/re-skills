---
name: exception-unwind-table-map
description: "Use when the user wants to use .eh_frame, .pdata/.xdata, or __unwind_info tables to recover stripped function bounds, stack frames, and handlers."
---

# Exception & Unwind Table Map

## Overview

Uses mandatory compiler unwind metadata—ELF `.eh_frame`/`.ARM.exidx`, PE `.pdata`/`.xdata`, and Mach-O `__unwind_info`—to locate true function start/end boundaries, frame sizes, callee-saved registers, and `try`/`catch` landing pads in stripped binaries.

**Tools:** `readelf -wf`, `objdump`, `llvm-readobj --unwind`, `Ghidra`, `rabin2`

**Not for:** Analyzing runtime crash dumps without binary unwind metadata (use `memory-dump-artifact-triage`).

## Workflow

1. Compute `SHA-256`, identify format/architecture, and locate the unwind table (`.eh_frame` + `.eh_frame_hdr`, `.ARM.exidx`, PE `.pdata`/`.xdata`, or Mach-O `__unwind_info`).
2. Parse Frame Description Entries (`FDE`s) or `RUNTIME_FUNCTION` triplets (`BeginAddress`, `EndAddress`, `UnwindInfoAddress`) to enumerate every function's exact virtual range.
3. Cross-check discovered ranges against the disassembler's function list to catch hidden, unreferenced, or dynamically dispatched functions.
4. Inspect personality routines and Language Specific Data Areas (`LSDA` / `.gcc_except_table` or PE `UNW_FLAG_EHANDLER`) to map exception landing pads and catch/cleanup blocks.
5. Extract stack frame allocation size and saved non-volatile registers from unwind opcodes to speed up ABI and struct analysis.

## Output Format

```markdown
# Unwind Table Map: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Table Format:** `<DWARF .eh_frame / ARM.exidx / PE .pdata / Mach-O __unwind_info>`
- **Function Entries:** `<count>`

## Recovered Ranges & Handlers
| Start VA | End VA | Size | Frame / Saved Regs | Personality / LSDA |
| --- | --- | --- | --- | --- |
| `0x<start>` | `0x<end>` | `0x<sz>` | `<bytes / regs>` | `<landing pad or none>` |

## Gaps vs Disassembler
- `0x<start>`–`0x<end>` — present in unwind table, missed by heuristic sweep.
```

## Common Pitfalls

- Do not assume leaf functions on Windows x64 appear in `.pdata`; tiny functions that do not allocate stack space or alter non-volatile registers are omitted.
- Do not forget cold/split function chunks (GCC/LLVM hot-cold splitting) create separate `FDE` or chained `.pdata` entries.
- Do not mistake `.eh_frame` personality routine references for user application logic; they are usually `__gxx_personality_v0`, `rust_eh_personality`, or `__CxxFrameHandler3`.
- Do not skip checking `LSDA` tables when reversing C++/Rust control flow—`catch`/`drop` paths look unreachable without them.
