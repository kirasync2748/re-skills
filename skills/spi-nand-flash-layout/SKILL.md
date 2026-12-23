---
name: spi-nand-flash-layout
description: "Use when the user wants to analyze raw SPI NOR/NAND flash dumps, detect page/OOB geometry, strip spare bytes, and map flash partitions."
---

# SPI & NAND Flash Layout Analysis

## Overview

Prepares raw hardware flash dumps for filesystem and bootloader analysis by detecting chip geometry (page size + spare/OOB layout), checking for bad blocks or ECC interleaving, stripping OOB into a clean separate copy, and mapping partition offsets.

**Tools:** `python3`, `xxd`, `binwalk`, `unblob`, `nanddump` (reference), `strings`

**Not for:** Live flash programming or destroying original hardware dump captures.

## Workflow

1. Compute and archive the `SHA-256` of the untouched raw dump; work exclusively on a separate copy.
2. Check whether the dump is **SPI NOR** (no OOB, clean power-of-two size, contiguous filesystems) or **raw NAND** (non-power-of-two size, repeating spare/ECC patterns every `2048+64`, `2048+128`, or `4096+256` bytes).
3. Measure repeating periodicity (e.g., `0xFF` padding bands, ECC bytes, bad-block markers) to confirm `page_size`, `oob_size`, and whether OOB sits at page end or interleaved per 512B subpage.
4. Strip OOB bytes into `<dump>.no_oob.bin`, verify ASCII strings and magic headers (`uImage`, `UBI#`, `SquashFS`, `JFFS2`) now align cleanly without split words.
5. Map contiguous partition boundaries (bootloader, env, kernel, rootfs, calibration/NVRAM, trailing `0xFF` free space) and hand off to `firmware-filesystem-archaeology` or `uboot-bootloader-image-map`.

## Output Format

```markdown
# Flash Layout Analysis: <raw_dump.bin>

## Dump Info
- **Raw SHA-256:** `<hash>`
- **Raw Size:** `<bytes>` (`<NOR / raw NAND with OOB>`)
- **Geometry:** `page=<2048/4096>B` · `oob=<64/128/256>B` · `interleaved=<yes/no>`
- **Clean Copy SHA-256:** `<hash of .no_oob.bin>`

## Partition Map (OOB-Stripped Offsets)
| Start Offset | End Offset | Size | Content / Magic | Note |
| --- | --- | --- | --- | --- |
| `0x000000` | `0x040000` | `256 KiB` | `<bootloader>` | Verified |
| `0x040000` | `0x060000` | `128 KiB` | `<env / NVRAM>` | Verified |
```

## Common Pitfalls

- Do not overwrite the original raw NAND dump when stripping OOB bytes—bad-block markers and ECC layout live inside OOB.
- Do not assume all NAND dumps place OOB strictly at the end of each 2 KiB page; many controllers interleave `(512B data + 16B OOB) × 4`.
- Do not miss bit-flips or erased `0xFF` blocks that confuse naive `binwalk` signature scans.
- Do not forget calibration/ART/factory partitions (Wi-Fi MAC, keys, serials)—never publish raw private device secrets.
