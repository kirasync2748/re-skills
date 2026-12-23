---
name: wasm-module-dissection
description: "Use when the user wants to dissect WebAssembly .wasm modules, inspect sections, imports, exports, linear memory, globals, and WAT."
---

# WebAssembly Module Dissection

## Overview

Parses `.wasm` binary modules into human-readable sections, type signatures, host imports/exports, linear memory initializers, function tables, and WebAssembly Text (`WAT`) disassembly for static auditing.

**Tools:** `wasm-objdump`, `wasm2wat`, `wasm-decompile`, `wasm-tools`, `strings`

**Not for:** Executing untrusted WASM modules inside a browser or host runtime.

## Workflow

1. Record the `.wasm` `SHA-256` and confirm magic bytes (`\0asm`) plus version (`0x01 0x00 0x00 0x00`).
2. List section headers (`Type`, `Import`, `Function`, `Table`, `Memory`, `Global`, `Export`, `Start`, `Element`, `Code`, `Data`, `Custom`).
3. Map every host `Import` and exported function/memory to identify the JS/WASI boundary and any `Start` function.
4. Inspect `Custom` sections (`name`, `producers`, `sourceMappingURL`, `.debug_*`) for compiler versions (Rust, Emscripten, Go/TinyGo, AssemblyScript) and symbol hints.
5. Dump `Data` segments for embedded strings/config blobs and convert targeted functions to `WAT` for exact logic review.

## Output Format

```markdown
# WASM Dissection: <module.wasm>

## File Info
- **SHA-256:** `<hash>`
- **Version / Size:** `v1` · `<bytes>` bytes
- **Toolchain Clue:** `<producers / runtime>` (`Verified` / `Inferred`)
- **Start Function:** `<func index or none>`

## Imports & Exports
| Direction | Module.Name | Kind / Signature | Note |
| --- | --- | --- | --- |
| Import | `env.<name>` | `(i32) -> i32` | `<host capability>` |
| Export | `<name>` | `func[<idx>]` | `<entry point>` |

## Data Segments & Custom Sections
| Section / Offset | Size | Note |
| --- | --- | --- |
| `Data[0]` (`mem+0x<off>`) | `<bytes>` | `<strings / tables>` |
```

## Common Pitfalls

- Do not assume exported names match internal Rust/C function names when `name` custom sections are stripped.
- Do not miss indirect calls (`call_indirect`) routed through the `Element` section function table.
- Do not forget that linear memory offsets in `Data` segments may use a global base expression rather than a constant integer.
- Do not overlook `Custom` sections carrying source maps, build metadata, or embedded data.
