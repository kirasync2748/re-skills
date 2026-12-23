---
name: compression-stream-identifier
description: "Use when the user wants to identify raw or headerless compressed streams (zlib, gzip, LZMA, XZ, LZ4, Zstd, Brotli, LZO) inside binaries or blobs."
---

# Compression Stream Identifier

## Overview

Pinpoints standard and headerless compression streams embedded inside firmware, containers, or packet captures by checking magic signatures, stream framing headers, entropy profiles, and safe trial decompression on copies.

**Tools:** `python3` (`zlib`, `lzma`, `bz2`), `binwalk`, `unblob`, `xxd`, `zstd`, `lz4`, `file`

**Not for:** Treating encrypted random data as compressed without verifying magic/headers or decompressing untrusted payloads without size limits (zip bombs).

## Workflow

1. Record the blob `SHA-256`, target offset, and entropy of the region (compressed data typically sits around `7.5`–`7.99` bits/byte with subtle framing structure vs flat encryption).
2. Check canonical magic headers:
   - `gzip`: `1F 8B 08` | `zlib`: `78 01`, `78 5E`, `78 9C`, `78 DA`
   - `XZ`: `FD 37 7A 58 5A 00` | `LZMA`: `5D 00 00 xx xx` | `bzip2`: `42 5A 68`
   - `LZ4 frame`: `04 22 4D 18` | `Zstd`: `28 B5 2F FD` | `LZO`: `89 4C 5A 4F`
3. If no container magic appears, test raw deflate (`zlib.decompressobj(-15)`), raw LZMA, or raw LZ4 block decompression only when a length prefix or code reference supports it.
4. Always enforce strict output size caps (`max_length`) during trial decompression to prevent decompression bombs.
5. Verify decompressed output contains valid structured data (ASCII, ELF/PE, JSON, tables) and record exact input/output sizes and trailing checksums.

## Output Format

```markdown
# Compression Stream ID: <target>

## Context
- **SHA-256:** `<hash>`
- **Offset / Stored Size:** `0x<off>` · `<bytes>` (H=`<entropy>`)

## Identified Stream
| Format | Magic / Header | Input Bytes | Output Bytes | Verification |
| --- | --- | --- | --- | --- |
| `<zlib / LZMA / Zstd / raw deflate>` | `<hex bytes>` | `<in>` | `<out>` | Verified (header + Adler/CRC / structured output) |

## Decompressed Payload Clue
- `<first bytes / magic / format of output>`
```

## Common Pitfalls

- Do not assume `78 9C` at a random offset is always a real zlib stream; verify the header satisfies `(cmf*256 + flg) % 31 == 0` and actually decompresses cleanly.
- Do not forget raw `DEFLATE` (no 2-byte zlib header, no 4-byte Adler-32) requires `wbits=-15` in Python `zlib`.
- Do not decompress untrusted inputs without an output size limit (`max_length`) in case of a bomb.
- Do not overlook vendor-stripped `LZMA` headers that omit the 8-byte uncompressed size field (common in embedded firmware).
