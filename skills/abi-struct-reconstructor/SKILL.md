---
name: abi-struct-reconstructor
description: "Use when the user wants to rebuild C or C++ structs, field offsets, padding, and vtables from disassembly memory accesses."
---

# ABI & Struct Layout Reconstructor

## Overview

Turns raw `[base + offset]` disassembly reads and writes into clean C structs and C++ vtable layouts so decompiled pseudocode actually makes sense.

**Tools:** `Ghidra`, `objdump`, `pahole`, `llvm-nm`

**Not for:** Network capture reversing or extracting firmware archives.

## Workflow

1. Confirm the ABI (System V x86_64, Win64, ARM64 AAPCS) and find the constructor or allocation call site.
2. Note the exact size passed to `malloc`, `operator new`, or reserved on the stack.
3. Log every `[base + offset]` load/store across the constructor and helper methods, recording access width (1, 2, 4, or 8 bytes).
4. Check `+0x00` and pointer-sized slots for vtable or RTTI pointers and map virtual slots to their target functions.
5. Output a C `typedef struct` with exact byte offsets and explicit `_pad_XX` or `_unknown_XX` placeholders for untouched gaps.

## Output Format

```markdown
# Struct Layout: <StructName>

## Context
- **ABI:** <System V x86_64 / Win64 / AAPCS64>
- **Size:** `0x<hex>` (<dec> bytes)
- **Allocator / Ctor:** `0x<addr>`

## C Definition
```c
typedef struct <StructName> {
    void** vtable;          /* +0x00 (8B) */
    uint32_t flags;         /* +0x08 (4B) */
    uint8_t _pad_0c[4];     /* +0x0C (4B) gap */
    const char* name_ptr;   /* +0x10 (8B) */
} <StructName>;
```

## Access Log
| Offset | Width | Seen In | Status |
| --- | --- | --- | --- |
| `+0x08` | `4B` | Read/Write @ `0x<addr>` | Verified |
```

## Common Pitfalls

- Do not assume an untouched gap is just compiler padding; mark uncertain gaps `_unknown_XX`.
- Do not mix up Win64 (`RCX, RDX, R8, R9`) and System V (`RDI, RSI, RDX, RCX`) argument registers.
- Do not guess signed vs unsigned without checking branch opcodes (`jl`/`jg` vs `jb`/`ja`).
- Do not flatten a union into sequential fields if different code paths reuse the same offset.
