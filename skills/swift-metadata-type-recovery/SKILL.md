---
name: swift-metadata-type-recovery
description: "Use when the user wants to recover Swift types, structs, enums, classes, protocols, and witness tables from Mach-O or ELF reflection metadata."
---

# Swift Metadata & Type Recovery

## Overview

Parses Swift reflection sections (`__swift5_types`, `__swift5_fieldmd`, `__swift5_proto`, `__swift5_reflstr`, `__swift5_builtin`, `__swift5_typeref`) to reconstruct structs, classes, enums, field names, and protocol conformances even when symbols are stripped.

**Tools:** `otool`, `nm`, `swift-demangle`, `llvm-readobj`, `jtool2`, `Ghidra`

**Not for:** Pure Objective-C selector dumping (use `objc-selector-class-dump`) or resigning macOS/iOS apps.

## Workflow

1. Record the `SHA-256`, target OS/arch, and confirm presence of `__swift5_*` sections inside `__TEXT` (Mach-O) or `swift5_*` sections (ELF).
2. Demangle any surviving `$s...` / `_T0...` symbols with `swift-demangle` to anchor module names and entry points.
3. Walk `__swift5_types` relative 32-bit pointers to enumerate nominal type descriptors (`struct`, `class`, `enum`), reading mangled names and access flags.
4. Resolve each descriptor's field descriptor in `__swift5_fieldmd` and field name strings in `__swift5_reflstr` to recover stored properties and enum cases.
5. Inspect `__swift5_proto` and `__swift5_protos` to list protocol conformance records and witness table addresses.

## Output Format

```markdown
# Swift Metadata Recovery: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Arch / Platform:** `<arm64 / x86_64>` · `<iOS / macOS / Linux>`
- **Metadata Sections:** `<__swift5_types, __swift5_fieldmd, ...>`

## Recovered Nominal Types
| Descriptor VA | Kind | Type Name | Fields / Cases | Status |
| --- | --- | --- | --- | --- |
| `0x<addr>` | `<struct/class/enum>` | `<Module.Type>` | `<field list>` | Verified |

## Protocol Conformances
| Type | Protocol | Witness Table VA |
| --- | --- | --- |
| `<Module.Type>` | `<Protocol>` | `0x<pwt>` |
```

## Common Pitfalls

- Do not treat Swift metadata section entries as absolute 64-bit pointers; Swift 5 uses signed 32-bit relative offsets from the field's own address.
- Do not forget Swift classes often inherit from `NSObject` and expose hybrid Objective-C metadata inside `__objc_*` sections.
- Do not miss indirect mangled type references inside `__swift5_typeref` that point back to other descriptors or built-ins.
- Do not overlook stripped reflection metadata when binaries compile with `-enable-library-evolution` or reflection-stripping flags.
