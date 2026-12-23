---
name: firmware-filesystem-archaeology
description: "Use when the user wants to carve and inspect embedded firmware images, SquashFS, JFFS2, CramFS, UBIFS, or rootfs contents safely."
---

# Firmware Filesystem Archaeology

## Overview

Scans raw vendor firmware images for embedded partitions, compressed filesystems (`SquashFS`, `JFFS2`, `CramFS`, `UBIFS`, `romfs`, `ext4`, `cpio`), safely extracts them read-only into an isolated staging directory, and audits startup scripts, configs, and binaries.

**Tools:** `binwalk`, `unblob`, `unsquashfs`, `jefferson`, `ubireader_extract_files`, `sasquatch`, `strings`

**Not for:** Flashing modified firmware images, bypassing secure boot, or raw NAND OOB stripping alone (use `spi-nand-flash-layout`).

## Workflow

1. Compute the firmware `SHA-256`, inspect header bytes and entropy profile (`binwalk -E` / `unblob`), and keep the original image untouched.
2. Map embedded signature offsets (bootloader, kernel, DTB, compressed filesystems, trailing config/checksum blocks).
3. Extract filesystems into an isolated non-root staging directory using `--no-dev` / symlink-safe options so device nodes and hostile symlinks cannot escape.
4. Inspect `/etc/inittab`, `/etc/init.d/`, `/etc/rc.d/`, `/etc/passwd`, web server configs, cron jobs, and custom vendor daemons.
5. Fingerprint custom binaries and kernel modules (`*.ko`) for follow-up analysis with triage/static skills.

## Output Format

```markdown
# Firmware Filesystem Audit: <image.bin>

## Image Info
- **SHA-256:** `<hash>`
- **Size / Entropy Notes:** `<bytes>` · `<compressed / encrypted regions>`

## Partition / Signature Map
| Offset | Size | Type / Format | Extraction Status |
| --- | --- | --- | --- |
| `0x<off>` | `0x<sz>` | `<SquashFS v4 LZMA / JFFS2>` | Verified |

## Rootfs Highlights
| Path | Item / Service | Finding |
| --- | --- | --- |
| `/etc/init.d/<svc>` | `<daemon>` | `<runs binary / config path>` |
```

## Common Pitfalls

- Do not extract firmware archives as `root`; crafted tar/cpio/SquashFS entries can create device nodes or traverse outside the staging folder.
- Do not ignore flat high-entropy regions (`~7.99 bits/byte`) without checking if the image is vendor-encrypted vs LZMA/XZ compressed.
- Do not miss vendor-modified SquashFS headers (`sqsh` vs `shsq` or custom LZMA dict flags)—try `sasquatch` or `unblob`.
- Do not overlook hard-linked BusyBox applets vs standalone custom binaries in `/bin` and `/sbin`.
