---
name: rust-binary-recovery
description: "Use when the user wants to recover Rust symbols, trait vtables, Result/Option layouts, panic locations, and async state machines from binaries."
---

# Rust Binary Recovery

## Overview

Navigates stripped or partially stripped Rust binaries by demangling v0/legacy symbols, anchoring on panic strings and source paths, separating monomorphized `core`/`std` code from crate logic, and mapping fat pointers and enums.

**Tools:** `Ghidra`, `rustfilt`, `nm`, `readelf`, `strings`, `objdump`

**Not for:** Extracting crate SBOM lists alone (use `go-rust-dependency-sbom`).

## Workflow

1. Compute `SHA-256`, verify Rust indicators (`rustc`, `core::panicking`, `.rs` paths, `rust_begin_unwind`), and note whether symbols use legacy (`_ZN`) or v0 (`_R`) mangling.
2. Demangle symbols with `rustfilt` and catalog `core::`/`alloc::`/`std::` helpers separately from user crate modules.
3. Anchor on panic `Location` structs (`file_ptr`, `file_len`, `line`, `col`) in `.rodata` to recover original `.rs` filenames and approximate function order.
4. Recognize Rust ABI idioms: `&str`/`&[T]` as `(ptr, len)` pairs, `Result<T, E>`/`Option<T>` discriminants + niche optimization, and `&dyn Trait` fat pointers `(data_ptr, vtable_ptr)`.
5. Identify `async fn` future state machines by large `match`-style discriminant jumps over captured locals inside `poll` methods.

## Output Format

```markdown
# Rust Binary Recovery: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Compiler / Mangling:** `<rustc commit or unknown>` · `<v0 / legacy / stripped>`

## Panic Locations & Crate Anchors
| Address | Source Path | Line:Col | Xref Function | Status |
| --- | --- | --- | --- | --- |
| `0x<addr>` | `src/main.rs` | `<L>:<C>` | `0x<func>` | Verified |

## Recovered Types & Trait Vtables
| Address | Symbol / Inferred Type | Layout / Slots | Status |
| --- | --- | --- | --- |
| `0x<vtable>` | `<TraitImpl>` | `drop, size, align, method0` | `Inferred` |
```

## Common Pitfalls

- Do not treat Rust strings as null-terminated C strings; consecutive literals are packed back-to-back and passed as `(ptr, len)`.
- Do not forget the first three slots of a Rust trait vtable are `drop_in_place`, `size`, and `align`.
- Do not assume enum discriminants are always explicit tags; niche optimization encodes `None`/`Err` into invalid values (such as null pointers).
- Do not mistake heavily inlined iterator or `fmt` boilerplate for custom business logic.
