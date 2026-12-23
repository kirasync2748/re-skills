---
name: pe-import-export-resource
description: "Use when the user wants to inspect Windows PE headers, imports, exports, delay-loads, resources, TLS callbacks, and Authenticode metadata."
---

# PE Import, Export & Resource Audit

## Overview

Dissects Windows Portable Executable (`PE32`/`PE32+`) headers, data directories, import/export tables, delay-load DLLs, `.rsrc` resources, TLS callbacks, rich header clues, and signature metadata purely statically.

**Tools:** `pefile`, `objdump`, `readpe`, `rabin2`, `sigcheck` / `osslsigncode`, `llvm-readobj`

**Not for:** Executing PE files or bypassing Authenticode verification and code protection.

## Workflow

1. Compute `SHA-256`, verify DOS (`MZ`) and PE (`PE\0\0`) signatures, record `Machine`, `Subsystem`, `TimeDateStamp`, and `Characteristics`/`DllCharacteristics`.
2. Inspect section headers for virtual-vs-raw size gaps, `RWX` permissions, non-standard names, and trailing overlay bytes.
3. Parse Import Address/Name Tables (`IAT`/`INT`), delay-load imports, bound imports, and exports (including ordinals and forwarders); record `imphash`.
4. Check `IMAGE_DIRECTORY_ENTRY_TLS` for pre-entry callbacks, `ENTRY_DEBUG` for PDB paths/CodeView GUIDs, and `ENTRY_SECURITY` for Authenticode status.
5. Walk `.rsrc` entries (icons, `VERSIONINFO`, manifests, `RCDATA`) and flag embedded payloads or mismatched manifest privileges.

## Output Format

```markdown
# PE Static Audit: <file.exe|dll>

## File Info
- **SHA-256:** `<hash>`
- **Imphash:** `<imphash>`
- **Target:** `<PE32/PE32+> · <x86/x64/ARM64> · <GUI/CUI/DLL>`
- **Compile Timestamp:** `<UTC ISO or zeroed/anomalous>`
- **PDB / Signature:** `<RSDS path or none> · <signed/unsigned/invalid>`

## Imports & Exports
| DLL / Table | Symbol / Ordinal | Note |
| --- | --- | --- |
| `<dll>` | `<api or #ord>` | `<capability note>` |

## TLS Callbacks & Resources
| Directory / Item | Offset / RVA | Size | Note |
| --- | --- | --- | --- |
| `TLS Callback[0]` | `0x<va>` | `—` | Runs before entry point |
| `RCDATA / <id>` | `0x<off>` | `<bytes>` | `<type / entropy>` |
```

## Common Pitfalls

- Do not trust `TimeDateStamp` blindly; reproducible builds and packers often zero or forge it.
- Do not miss ordinal-only imports or delay-load descriptors (`IMAGE_DIRECTORY_ENTRY_DELAY_IMPORT`).
- Do not overlook TLS callbacks in `.tls` that execute before `AddressOfEntryPoint`.
- Do not confuse `VirtualSize > SizeOfRawData` (normal `.bss` zero-fill) with packing unless raw bytes are missing or compressed.
