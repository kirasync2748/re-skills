---
name: indirect-call-table-audit
description: "Use when the user wants to resolve indirect calls, jump tables, function pointer arrays, plugin registries, and callback dispatch tables."
---

# Indirect Call & Table Audit

## Overview

Resolves opaque `call rax`, `blr x8`, and `jmp [table + reg*8]` edges back to concrete target functions by cataloging jump tables, command handler arrays, vtables, and runtime-registered callback tables.

**Tools:** `Ghidra`, `objdump`, `readelf`, `rizin`, `python3`

**Not for:** Full C++ RTTI class recovery (use `cpp-rtti-vtable-hierarchy`) or unpacking self-modifying stubs (use `packer-stub-fingerprint`).

## Workflow

1. Record `SHA-256`, architecture, and list indirect call/jump sites (`call reg`, `call [mem]`, `blr`, `br`) inside the target module or function.
2. Locate backing pointer arrays in `.rodata`, `.data.rel.ro`, `.data`, or `.rdata` and determine entry stride (e.g., 4-byte relative offsets, 8-byte pointers, or `{key, fn_ptr}` structs).
3. Verify table bounds by checking the preceding `cmp`/`sub` + conditional branch guard (`ja`/`b.hi`) or null terminator.
4. Resolve each slot to its target VA (applying image base or relative-offset arithmetic), confirming each target points to a valid instruction boundary.
5. Tag any inferred handler purpose or command ID meaning as `Inferred` and feed resolved edges back into the control-flow map.

## Output Format

```markdown
# Indirect Call Table Audit: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Dispatch Site:** `0x<call_va>` (`<instruction>`)
- **Table Base / Stride / Count:** `0x<tbl>` · `<N>B` · `<count>` entries

## Resolved Entries
| Index / Key | Slot VA | Raw Value | Target VA | Handler / Note | Status |
| --- | --- | --- | --- | --- | --- |
| `0x00` | `0x<slot>` | `0x<raw>` | `0x<target>` | `<name>` | Verified / `Inferred` |
```

## Common Pitfalls

- Do not treat PIE position-independent jump tables as absolute pointers; entries are often signed 32-bit offsets relative to the table base (`table_base + *(int32_t*)slot`).
- Do not forget that relocations in `.rela.dyn` populate `.data.rel.ro` tables at load time; inspect raw bytes alongside relocation records.
- Do not run past the end of a switch jump table into unrelated `.rodata` strings; verify the bounds check instruction.
- Do not miss struct-based dispatch tables pairing string/ID keys with function pointers (`{const char *cmd, fn_t cb}`).
