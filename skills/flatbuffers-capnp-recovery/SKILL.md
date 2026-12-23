---
name: flatbuffers-capnp-recovery
description: "Use when the user wants to reverse FlatBuffers or Cap'n Proto binary buffers into vtable/struct field layouts and draft schemas."
---

# FlatBuffers & Cap'n Proto Recovery

## Overview

Inspects zero-copy serialized buffers (`FlatBuffers` and `Cap'n Proto`) directly from raw bytes or embedded reflection schemas (`.bfbs`, `CodeGeneratorRequest`) to reconstruct tables, structs, vtable slots, strings, vectors, and unions.

**Tools:** `flatc`, `capnp`, `python3`, `xxd`, `strings`

**Not for:** Protobuf varint decoding (use `protobuf-schema-recovery`) or custom packed container formats (use `custom-container-format-map`).

## Workflow

1. Record the buffer/binary `SHA-256` and check format markers:
   - **FlatBuffers:** 4-byte LE root table offset at `0x00` (optional 4-char file identifier at `0x04..0x07`, optional 4-byte size prefix).
   - **Cap'n Proto:** segment count word (`count-1` as LE `uint32` at `0x00`) followed by segment lengths in 8-byte words.
2. Check if the binary embeds a reflection binary schema (`.bfbs` magic or Cap'n Proto schema nodes) before reversing offsets manually.
3. For FlatBuffers, follow the root table's signed 32-bit `soffset` backward to its vtable, read `vtable_size`, `object_size`, and per-field offsets (`0` = absent/default).
4. For Cap'n Proto, walk 64-bit word pointers (struct pointer type `0`, list pointer type `1`, far pointer type `2`), recording data section word count and pointer section count.
5. Output a draft `.fbs` or `.capnp` schema marking exact slot indices and tagging guessed field names as `Inferred`.

## Output Format

```markdown
# Zero-Copy Schema Recovery: <sample>

## Context
- **SHA-256:** `<hash>`
- **Format:** `<FlatBuffers / Cap'n Proto>` (`size-prefixed` / `raw`)
- **File ID / Segments:** `<4-char ID or segment count>`

## Field / Slot Map
| Slot / Index | Offset / Word | Kind / Width | Observed Value | Name / Status |
| --- | --- | --- | --- | --- |
| `vtable[0]` | `+0x04` | `u32` | `<val>` | `<field0>` (`Inferred`) |
| `vtable[1]` | `+0x08` | `string` | `"<text>"` | `<field1>` (Verified type) |
```

## Common Pitfalls

- Do not forget FlatBuffers vtable offsets (`soffset_t`) are **subtracted** from the table address (`vtable = table_addr - soffset`).
- Do not miss 4-byte size-prefixed FlatBuffers streams where the root offset sits at `0x04` instead of `0x00`.
- Do not forget Cap'n Proto strings and lists are 8-byte aligned and Cap'n Proto structs XOR scalar default values if non-zero defaults are defined.
- Do not confuse a `0` vtable entry (omitted/default field) with a missing or corrupt slot.
