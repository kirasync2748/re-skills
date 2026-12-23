---
name: stripped-libc-runtime-id
description: "Use when the user wants to fingerprint statically linked libc or runtime libraries (glibc, musl, uClibc, newlib, MSVCRT) in stripped binaries."
---

# Stripped libc & Runtime Identification

## Overview

Identifies statically linked C standard libraries and embedded runtimes inside stripped executables so analysts can separate boilerplate library code from application logic and avoid wasting hours reversing `malloc` or `printf`.

**Tools:** `strings`, `readelf`, `objdump`, `Ghidra` (FIDB), `rizin` (zignatures), `yara`

**Not for:** Guessing exact patch versions from a single generic error message without cross-checking multiple markers.

## Workflow

1. Compute `SHA-256`, confirm the binary is statically linked (no `PT_INTERP` / `DT_NEEDED` or static CRT in PE), and note architecture + endianness.
2. Search `.rodata`/`.rdata` for runtime banners and distinctive error strings: `glibc` (`GNU C Library`, `__libc_start_main`), `musl` (compact POSIX tables, `musl` loader paths), `uClibc-ng`, `newlib` (`_impure_ptr`), or `MSVCRT`/`UCRT`.
3. Inspect startup stubs (`_start` -> `__libc_start_main` / `__libc_start_init` / `__scrt_common_main_seh`) to separate CRT bootstrap from user `main`.
4. Match known syscall wrappers, allocator signatures (`ptmalloc2` arenas vs `musl` `mallocng`), and library signatures (Ghidra Function ID / rizin FLIRT zignatures).
5. Record confirmed library boundaries and label any version estimate without an explicit banner as `Inferred`.

## Output Format

```markdown
# Static Runtime ID: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Arch / Linkage:** `<arch> · static`

## Runtime Fingerprint
| Component | Detected Library | Version Clue | Evidence (Offset / String) | Confidence |
| --- | --- | --- | --- | --- |
| `libc / CRT` | `<glibc/musl/uClibc/MSVCRT>` | `<ver or unknown>` | `0x<off>` (`<marker>`) | Verified / `Inferred` |

## Entry Point Trace
- **`_start`:** `0x<addr>` -> **`<libc init>`:** `0x<addr>` -> **`main` (`Inferred`):** `0x<addr>`
```

## Common Pitfalls

- Do not assume a single string like `"Permission denied"` identifies `glibc`; compare multiple strings and allocator behavior.
- Do not forget `musl` binaries rarely embed a version banner, unlike `glibc` release strings.
- Do not ignore statically linked OpenSSL/mbedTLS/zlib alongside `libc`—mark their address ranges separately.
- Do not pass off FLIRT/FIDB guessed names as original debug symbols; tag them `Inferred`.
