---
name: uboot-bootloader-image-map
description: "Use when the user wants to inspect U-Boot legacy uImage or FIT images, load addresses, entry points, environments, and boot scripts."
---

# U-Boot Bootloader Image Map

## Overview

Parses U-Boot legacy `uImage` (`0x27051956`), Flattened Image Tree (`FIT` / `.itb` with FDT magic `0xD00DFEED`), and U-Boot environment blocks (`bootcmd`, `bootargs`) to recover memory maps, compression, kernel/ramdisk/DTB components, and verification metadata.

**Tools:** `dumpimage`, `mkimage -l`, `fdtget`, `fdtdump`, `binwalk`, `strings`, `xxd`

**Not for:** Bypassing verified boot (FIT signature checks) or modifying bootloader flash partitions.

## Workflow

1. Record the image `SHA-256` and check offset `0x00` (or scanned offsets) for legacy `uImage` magic `0x27051956` or FIT/FDT magic `0xD00DFEED`.
2. For legacy `uImage`, parse the 64-byte big-endian header: header/data CRCs, timestamp, data size, load address, entry point, OS, arch, image type (`kernel`, `ramdisk`, `multi`, `script`), and compression.
3. For `FIT` images, dump `/images`, `/configurations`, load/entry addresses, hash nodes (`sha256`), and signature descriptors read-only.
4. Locate and parse U-Boot environment blocks (4-byte CRC32 followed by null-terminated `key=value` pairs ending in `\0\0`) for `bootcmd`, `bootargs`, `mtdparts`, and console settings.
5. Extract `script` payloads (skipping the 8-byte script size header on legacy images) to inspect boot sequencing and fallback logic.

## Output Format

```markdown
# U-Boot Image Map: <image>

## File Info
- **SHA-256:** `<hash>`
- **Format:** `<Legacy uImage / FIT .itb / U-Boot Env>`

## Component Table
| Name / Index | Type | Arch / OS | Load Addr | Entry Addr | Size / Comp |
| --- | --- | --- | --- | --- | --- |
| `<kernel@1>` | `kernel` | `arm64 / linux` | `0x<load>` | `0x<entry>` | `<bytes / lz4>` |

## Boot Environment / Script
- **`bootargs`:** `<value>`
- **`bootcmd`:** `<value>`
```

## Common Pitfalls

- Do not forget U-Boot legacy headers are **big-endian**, even when wrapping little-endian ARM or MIPS kernels.
- Do not confuse the `uImage` load address with the raw kernel's expected physical RAM address on stripped binaries.
- Do not skip the 4-byte CRC32 header when verifying or parsing raw U-Boot environment partitions.
- Do not miss redundant U-Boot environment copies (flag byte at offset `0x04`) when two env sectors exist.
