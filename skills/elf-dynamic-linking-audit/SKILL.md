---
name: elf-dynamic-linking-audit
description: "Use when the user wants to inspect ELF program headers, DT_NEEDED libraries, PLT/GOT entries, relocations, RPATH, and hardening flags."
---

# ELF Dynamic Linking Audit

## Overview

Audits Linux/Unix ELF dynamic linking metadata to map runtime library dependencies, loader search paths, exported/imported symbols, init/fini hooks, and binary hardening posture without executing the file.

**Tools:** `readelf`, `ldd` (avoid on untrusted files), `objdump`, `nm`, `checksec`, `patchelf` (read-only flags)

**Not for:** Running untrusted binaries via `ldd` or reconstructing internal C structs from disassembly.

## Workflow

1. Record the ELF `SHA-256`, class (`ELF32`/`ELF64`), endianness, ABI, and `PT_INTERP` path with `readelf -h -l`.
2. Enumerate `PT_DYNAMIC` entries (`DT_NEEDED`, `DT_SONAME`, `DT_RPATH`, `DT_RUNPATH`, `DT_INIT`, `DT_INIT_ARRAY`, `DT_FINI_ARRAY`, `DT_FLAGS_1`).
3. Dump `.dynsym`, symbol versions (`.gnu.version*`), and relocation tables (`.rela.plt`, `.rela.dyn`) to map imports and exports.
4. Check `GNU_STACK`, `GNU_RELRO` + `BIND_NOW` (partial vs full RELRO), `PIE` (`ET_DYN` + `DF_1_PIE`), and stack canary symbols (`__stack_chk_fail`).
5. Flag suspicious writable/executable segments (`RWE`), unversioned `$ORIGIN` search paths, or unexpected `DT_INIT_ARRAY` constructors.

## Output Format

```markdown
# ELF Dynamic Audit: <binary>

## File Info
- **SHA-256:** `<hash>`
- **ELF Header:** `<ELF64/32> · <arch> · <ET_DYN/ET_EXEC>`
- **Interpreter:** `<PT_INTERP path or static>`

## Dynamic Dependencies & Search Paths
| Tag | Value | Note |
| --- | --- | --- |
| `DT_NEEDED` | `libc.so.6` | Standard runtime |
| `DT_RUNPATH` | `<value or none>` | `<search path scope>` |

## Hardening & Hooks
- **RELRO / BIND_NOW:** `<Full / Partial / None>`
- **NX / PIE / Canary:** `<status>`
- **Init Constructors:** `0x<addr>` (`<section>`)

## Notable Symbols / Relocations
| Address / Slot | Symbol | Binding / Version | Status |
| --- | --- | --- | --- |
| `0x<got_addr>` | `<name>` | `<GLOBAL / WEAK>` | Verified |
```

## Common Pitfalls

- Do not run `ldd` on untrusted ELF files; it can execute loader/interpreter code—use `readelf -d` instead.
- Do not confuse `ET_DYN` shared libraries with PIE executables; check `DF_1_PIE` and `PT_INTERP`.
- Do not treat `DT_RPATH` and `DT_RUNPATH` identically; `DT_RUNPATH` is overridden by `LD_LIBRARY_PATH` and only applies to direct dependencies.
- Do not overlook `.preinit_array` or `.init_array` entries that run before `main`.
