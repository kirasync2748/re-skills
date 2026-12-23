---
name: golang-pclntab-recovery
description: "Use when the user wants to recover Go function names, source files, line tables, and runtime types from .gopclntab in stripped Go binaries."
---

# Go pclntab & Type Recovery

## Overview

Restores function names, package paths, source filenames, and line numbers from Go's `.gopclntab` table—even in stripped binaries—and maps Go ABI calling conventions, strings, slices, and interface tables (`itab`).

**Tools:** `readelf`, `objdump`, `nm`, `go tool objdump`, `Ghidra` (GoAnalyzer / scripts), `rizin`

**Not for:** Auditing `go.buildinfo` dependency lists alone (use `go-rust-dependency-sbom`).

## Workflow

1. Record the `SHA-256` and confirm the Go runtime version (`go1.18+` register ABI vs older stack ABI) and `.gopclntab` / `__gopclntab` section or magic header (`0xFFFFFFF0`, `0xFFFFFFF1`, `0xFFFFFFFA`, `0xFFFFFFFB`, `0xFFFFFFFC`).
2. Parse the `pcHeader` (`quantum`, `ptrSize`, `nfunc`, `nfiles`, `textStart`, `funcnameOffset`, `cuOffset`, `filetabOffset`, `functabOffset`) for the detected Go version.
3. Map `functab` entries to function start virtual addresses and original Go package/function names (excluding `runtime.*`, `internal/*`, and stdlib noise when focusing on user code).
4. Locate `.rodata` Go strings (`{ptr, len}`), slices (`{ptr, len, cap}`), and `moduledata` / `type:` descriptors (`runtime._type`).
5. Inspect `morestack_noctxt` prologue checks and `itab` interface dispatch slots when reconstructing application behavior.

## Output Format

```markdown
# Go pclntab Recovery: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Go Version / ABI:** `<go1.xx>` · `<regabi / stackabi>`
- **pclntab Magic / Offset:** `0x<magic>` @ `0x<off>` (`<nfunc>` funcs, `<nfiles>` files)

## User Package Functions
| Entry VA | Function Name | Source File | Note |
| --- | --- | --- | --- |
| `0x<addr>` | `main.<func>` | `<file.go>` | `<summary>` |

## Notable Types / Interfaces
| Address | Type / Itab | Kind / Size | Status |
| --- | --- | --- | --- |
| `0x<addr>` | `<pkg.Type>` | `<struct / interface>` | Verified / `Inferred` |
```

## Common Pitfalls

- Do not assume a single `.gopclntab` layout across Go releases; header fields shifted in Go 1.16 (`0xFFFFFFFA`), 1.18 (`0xFFFFFFF0`), and 1.20 (`0xFFFFFFF1`).
- Do not forget Go 1.17+ on x86-64/ARM64 switched from stack-only arguments to register-based ABI (`RAX, RBX, RCX, RDI, RSI, R8–R11`).
- Do not confuse Go's stacked-memory guard (`runtime.morestack_noctxt`) in function prologues with custom anti-debug code.
- Do not assume `.gopclntab` is removed by `-s -w`; it remains required for stack traces and GC unless obfuscated (e.g., `garble`).
