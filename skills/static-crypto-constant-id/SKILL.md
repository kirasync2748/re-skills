---
name: static-crypto-constant-id
description: "Use when the user wants to identify crypto algorithms, hashes, PRNGs, and encodings via static S-boxes, IVs, magic constants, and instruction patterns."
---

# Static Crypto Constant Identification

## Overview

Spots symmetric ciphers, hashes, asymmetric primitives, checksums, and encodings inside binaries by matching canonical constants (S-boxes, round constants, initial vectors), instruction signatures (`AES-NI`, `SHA`), and loop structures—then verifies the code actually implements the algorithm.

**Tools:** `findcrypt` / `yara`, `strings`, `Ghidra`, `objdump`, `python3`

**Not for:** Breaking cryptography, recovering private keys, or assuming a constant match proves the primitive is implemented correctly or securely.

## Workflow

1. Record the binary `SHA-256` and endianness; scan both little-endian and big-endian representations of known constants.
2. Check for canonical tables and IVs: AES S-box/Rcon (`63 7c 77 7b`), ChaCha20/Salsa20 (`expand 32-byte k`), MD5/SHA-1/SHA-256/SHA-512 IVs (`0x6a09e667`), CRC32 (`0xedb88320`), Base64 alphabets, and RC4 KSA/PRGA loops.
3. Look for hardware crypto instructions (`aesenc`, `sha256rnds2`, `aese`/`aesmc`, `pmull`) that operate without software lookup tables.
4. Trace xrefs from each constant hit to the enclosing function to confirm round count, block size, padding, mode (`ECB`/`CBC`/`CTR`/`GCM`), and whether it is a custom tweak.
5. Flag non-standard alphabets, tweaked magic constants, hardcoded keys/IVs (never expose live production secrets), and verify whether constants belong to a linked library (OpenSSL, mbedTLS).

## Output Format

```markdown
# Static Crypto ID: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Endianness / Arch:** `<LE/BE> · <arch>`

## Identified Primitives
| Offset / VA | Constant / Op Pattern | Algorithm (Candidate) | Xref Func | Deviation / Note | Status |
| --- | --- | --- | --- | --- | --- |
| `0x<off>` | `63 7c 77 7b ...` | `AES S-box` | `0x<fn>` | `<standard / custom>` | Verified / `Inferred` |
```

## Common Pitfalls

- Do not assume every `0x67452301` or `0xedb88320` hit means standard crypto; verify the full IV set and actual round logic.
- Do not miss endianness flips when scanning byte arrays vs 32-bit immediate operands in disassembly.
- Do not overlook Base64 or XOR loops that use no external constant table—check shifts, masks, and `0x3d` (`=`) padding checks.
- Do not forget constant-time/bitsliced AES or hardware `AES-NI` implementations contain zero S-box tables.
