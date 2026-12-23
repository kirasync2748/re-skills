---
name: custom-container-format-map
description: "Use when the user wants to document custom archive, asset pack, or binary file container formats with headers, TOCs, entries, and checksums."
---

# Custom Container Format Map

## Overview

Maps proprietary or undocumented binary archive/package formats (asset bundles, firmware wrappers, `.pak`/`.dat`/`.bin` blobs) into clean byte-offset specifications covering file headers, directory/TOC tables, compression flags, padding alignment, and integrity checks.

**Tools:** `python3`, `xxd`, `010 Editor` templates (conceptual), `binwalk`, `Ghidra`

**Not for:** Standard ZIP/TAR/SquashFS archives (use `firmware-filesystem-archaeology`) or live wire protocols (use `protocol-frame-dissector`).

## Workflow

1. Compute the container `SHA-256` and size; inspect the first 128 bytes and last 64 bytes (footers/trailers are common for TOC offsets!).
2. Identify magic bytes, format version, endianness, entry count, and pointer/offset to the Table of Contents (`TOC`).
3. Parse sample TOC entries to measure fixed vs variable entry stride, filename encoding (fixed buffer, null-terminated, or string table offset), compressed vs uncompressed sizes, flags, and payload offsets.
4. Check alignment/padding between payloads (e.g., 16B, 512B, 4096B boundaries) and verify that `offset + stored_size` tiles cleanly without unexplained gaps or overlaps.
5. Verify suspected entry CRCs/hashes and any compression streams (hand off to `compression-stream-identifier`); cross-check against parser code in the reader binary when available.

## Output Format

```markdown
# Container Format Spec: <format / file>

## File Info
- **SHA-256:** `<hash>`
- **Size / Endianness:** `<bytes>` · `<LE / BE>`
- **Header Magic / Version:** `<hex / ASCII>` · `v<n>`

## Header Layout
| Offset | Size | Field | Value | Status |
| --- | --- | --- | --- | --- |
| `0x00` | `4B` | `magic` | `<bytes>` | Verified |
| `0x04` | `4B` | `version` | `<n>` | `Inferred` |
| `0x08` | `4B` | `entry_count` | `<count>` | Verified |

## Sample TOC Entries
| # | Name / ID | Data Offset | Stored Size | Raw Size | Flags / Comp |
| --- | --- | --- | --- | --- | --- |
| `0` | `<name>` | `0x<off>` | `<bytes>` | `<bytes>` | `<flag>` |
```

## Common Pitfalls

- Do not forget trailer-based formats (like ZIP) store the entry directory at the end of the file rather than right after the header.
- Do not assume offsets are relative to file start (`0x00`); many containers measure offsets relative to the end of the header or start of the data pool.
- Do not ignore unused alignment padding between entries when verifying contiguous layout math.
- Do not overwrite the original container while prototyping read-only extraction scripts.
