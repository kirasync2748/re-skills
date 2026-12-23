---
name: macho-load-commands-audit
description: "Use when the user wants to inspect Mach-O or fat universal headers, load commands, dylib links, rpaths, entitlements, and code signatures."
---

# Mach-O Load Commands Audit

## Overview

Examines macOS/iOS Mach-O binaries and fat (universal) slices to map segments, linked frameworks, `@rpath`/`@executable_path` resolution, entry points, Objective-C/Swift section presence, code signature blobs, and embedded entitlements.

**Tools:** `otool`, `lipo`, `nm`, `codesign`, `jtool2`, `llvm-objdump`, `rabin2`

**Not for:** Resigning, patching entitlements, or bypassing Gatekeeper/SIP/AMFI checks.

## Workflow

1. Record the `SHA-256` and check magic bytes (`0xFEEDFACF`, `0xCAFEBABE`, etc.); list architecture slices if it is a universal/fat binary.
2. Dump Mach-O header flags (`MH_PIE`, `MH_TWOLEVEL`, `MH_NO_HEAP_EXECUTION`) and all load commands (`LC_SEGMENT_64`, `LC_MAIN`, `LC_UNIXTHREAD`, `LC_UUID`).
3. Enumerate `LC_LOAD_DYLIB`, `LC_LOAD_WEAK_DYLIB`, `LC_REEXPORT_DYLIB`, `LC_RPATH`, and `LC_ID_DYLIB` entries.
4. Check `LC_FUNCTION_STARTS`, `LC_SYMTAB`, `LC_DYSYMTAB`, `LC_ENCRYPTION_INFO_64` (`cryptid`), and `LC_BUILD_VERSION` (platform/minOS/SDK).
5. Inspect `LC_CODE_SIGNATURE` read-only for Team ID, CDHash, hardened runtime flags, and embedded XML entitlements plist.

## Output Format

```markdown
# Mach-O Audit: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Slices / Arch:** `<arm64 / x86_64>` · `<MH_EXECUTE/MH_DYLIB>`
- **Build Version:** `<platform> · minOS <ver> · SDK <ver>`
- **Encryption (`cryptid`):** `<0 unencrypted / 1 encrypted>`

## Load Commands & Dylibs
| Command | Value | Note |
| --- | --- | --- |
| `LC_LOAD_DYLIB` | `<path>` | `<weak / reexport / normal>` |
| `LC_RPATH` | `<path>` | `<note>` |

## Signature & Entitlements
- **Hardened Runtime / Flags:** `<flags>`
- **Entitlements:** `<key: value summary>`
```

## Common Pitfalls

- Do not confuse Java `.class` files with fat Mach-O binaries; both start with `0xCAFEBABE`—check the architecture count field at offset `0x04`.
- Do not miss `LC_LOAD_WEAK_DYLIB` or `LC_LAZY_LOAD_DYLIB` when auditing dynamic dependencies.
- Do not forget `LC_CODE_SIGNATURE` entitlements can exist even on ad-hoc signed binaries.
- Do not analyze the wrong slice of a universal binary without specifying `-arch`.
