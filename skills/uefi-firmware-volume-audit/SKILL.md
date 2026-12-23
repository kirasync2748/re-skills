---
name: uefi-firmware-volume-audit
description: "Use when the user wants to inspect UEFI BIOS/SPI flash images, firmware volumes, GUIDs, PEI/DXE/SMM drivers, and security posture."
---

# UEFI Firmware Volume Audit

## Overview

Parses PC/server/ARM UEFI flash images (`FD`/`ROM`/`CAP`) into Intel Flash Descriptor regions (`IFD`, `ME`, `GbE`, `BIOS`), Firmware Volumes (`FV`), FFS files, GUID-named `PEI`/`DXE`/`SMM` modules, and depex/PE32 sections statically.

**Tools:** `UEFIExtract`, `UEFITool`, `ifdtool`, `chipsec_util` (read-only image mode), `pefile`, `strings`

**Not for:** Flashing modified BIOS chips, disabling Secure Boot/Boot Guard, or writing SMM exploits.

## Workflow

1. Record the dump `SHA-256` and size (typically power-of-two MiB: 8, 16, 32 MiB); inspect Intel Flash Descriptor (`0x0FF0A55A` at `0x10`) if present.
2. Walk Firmware Volumes (`_FVH` signature) using `UEFIExtract` / `UEFITool` to list `PEI`, `DXE`, and `SMM` modules with their GUIDs, human-readable names, and section types.
3. Inventory extracted PE32/TE images for non-standard/OEM drivers, `NVRAM` default variables (`Setup`, `BootOrder`, `PK`/`KEK`/`db`/`dbx`), and microcode blobs.
4. Note driver dependency expressions (`DEPEX`) and SMM handler GUIDs (`EFI_SMM_SW_DISPATCH2_PROTOCOL`) for targeted static review.
5. Check presence of vendor signing manifests (Intel Boot Guard / ACM / capsule headers) and keep the dump strictly read-only.

## Output Format

```markdown
# UEFI Firmware Audit: <bios.bin>

## Image Info
- **SHA-256:** `<hash>`
- **Size / Descriptor:** `<MiB>` · `<IFD present / raw FV / capsule>`
- **Regions:** `IFD`, `ME`, `GbE`, `BIOS` (exact offsets/sizes)

## Notable Firmware Volumes & Modules
| FV / Region | GUID | Module Name | Type | Notes |
| --- | --- | --- | --- | --- |
| `FVMAIN` | `<guid>` | `<module>` | `<PEI/DXE/SMM>` | `<depex / role>` |

## NVRAM / Security Indicators
- `<PK/KEK/db presence, Boot Guard / capsule metadata>`
```

## Common Pitfalls

- Do not overlook Intel capsule headers (`EFI_CAPSULE_HEADER`) or vendor wrapper bytes around `.bin`/`.cap` updates before scanning `_FVH`.
- Do not confuse `TE` (Terse Executable) PEI headers with corrupt PE32 files; `TE` strips unused DOS/PE fields and starts with `VZ`.
- Do not miss LZMA/EFI-compressed nested Firmware Volumes hiding the majority of `DXE`/`SMM` drivers.
- Do not rely on human-readable module strings alone—always record the exact module `GUID` as the canonical identifier.
