---
name: tls-global-state-mapping
description: "Use when the user wants to map global variables, .bss/.data state, thread-local storage slots, init constructors, and mutable singletons."
---

# TLS & Global State Mapping

## Overview

Catalogs program-wide mutable state—`.data`, `.bss`, `.tdata`/`.tbss`, PE `.tls`, macOS `__thread_vars`, and static initializer constructors—showing who reads, writes, locks, and initializes each slot across threads.

**Tools:** `Ghidra`, `readelf`, `objdump`, `nm`, `rizin`

**Not for:** Heap-allocated struct layout work (use `abi-struct-reconstructor`) or PE TLS callback triage alone (use `pe-import-export-resource`).

## Workflow

1. Record `SHA-256`, architecture, and list data sections (`.data`, `.bss`, `.data.rel.ro`, `.tdata`, `.tbss`, `.tls`, `__thread_data`, `__thread_bss`).
2. Identify thread-local storage accesses by ABI pattern (`fs:[off]` on Linux x86-64, `gs:[0x58]` TLS array on Win64, `tpidr_el0` on ARM64, or `__tls_get_addr`).
3. List static constructors (`.init_array`, `.CRT$XCU`, `__mod_init_func`, TLS callbacks) that populate globals or singletons before `main`.
4. For each key global/TLS address, record initial value, byte width, readers, writers, and nearby mutex/atomic guards (`lock cmpxchg`, `ldaxr`/`stlxr`).
5. Group related adjacent globals into probable state structs and tag guessed names as `Inferred`.

## Output Format

```markdown
# Global & TLS State Map: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Arch / TLS Model:** `<arch>` · `<local-exec / initial-exec / global-dynamic / PE TLS>`

## State Inventory
| Address / TLS Off | Section | Width | Init Value / Ctor | Writers | Readers | Name |
| --- | --- | --- | --- | --- | --- | --- |
| `0x<addr>` | `.bss` | `8B` | `0x0` (`0x<ctor>`) | `0x<fn>` | `0x<fn>` | `<g_state>` (`Inferred`) |

## Synchronization Notes
- `<address>`: guarded by `<mutex / atomic / none observed>`.
```

## Common Pitfalls

- Do not confuse `fs:0x28` (Linux x86-64 stack canary) or `gs:0x30`/`gs:0x60` (Windows TEB/PEB) with user TLS variables.
- Do not assume `.bss` variables stay zero; check `.init_array` / `.CRT$XCU` and dynamic relocations first.
- Do not overlook `.data.rel.ro` (RELRO), which holds pointer tables initialized by the loader and then locked read-only.
- Do not miss RIP-relative or ADRP+ADD addressing sequences that hide cross-references from naive scans.
