---
name: binary-triage-fingerprint
description: "Use when the user wants a fast first-pass fingerprint of an unknown binary, its hashes, architecture, compiler, and hardening flags."
---

# Binary Triage & Fingerprint

## Overview

Establishes the ground-truth identity of an unknown executable or library before loading it into a disassembler: cryptographic hashes, magic bytes, container format, CPU architecture, compiler/toolchain clues, entropy profile, and mitigation flags.

**Tools:** `file`, `sha256sum`, `readelf`, `objdump`, `rabin2`, `diec`, `strings`

**Not for:** Executing untrusted samples, deep CFG mapping, or format-specific deep dives covered by sibling skills.

## Workflow

1. Confirm the file path and keep the artifact read-only; never run unknown binaries on the host.
2. Compute `SHA-256` (and optionally `imphash` or `ssdeep` for similarity tracking) and inspect the first 64 header bytes for magic signatures.
3. Identify container format (`ELF`, `PE`, `Mach-O`, `WASM`, `DEX`, raw blob), architecture, bitness, endianness, and entry point.
4. Check section entropy, overlay/trailing bytes, signature/debug directories, and hardening flags (`NX`/`DEP`, `PIE`/`ASLR`, `RELRO`, stack canary, `CET`/`CFG`).
5. Route the next step to the matching format or language recovery skill based on confirmed evidence.

## Output Format

```markdown
# Binary Triage: <filename>

## Identity
- **SHA-256:** `<hash>`
- **Size:** `<bytes>` bytes
- **Format / Arch:** `<ELF/PE/Mach-O> · <arch> · <32/64-bit> · <endian>`
- **Entry Point:** `0x<addr>`
- **Toolchain Clues:** `<compiler / linker / runtime>` (Verified / `Inferred`)

## Security Mitigations & Sections
| Check / Section | Value | Note |
| --- | --- | --- |
| `PIE / ASLR` | `<Enabled/Disabled>` | `<evidence>` |
| `.text` | `0x<off>` · `H=<entropy>` | `<normal / packed indicator>` |

## Recommended Next Skill
- `<skill-slug>` — <reason grounded in header or section evidence>
```

## Common Pitfalls

- Do not trust file extensions (`.bin`, `.dll`, `.elf`); verify magic bytes at offset `0x00`.
- Do not confuse trailing overlay data or embedded archives with malformed headers.
- Do not assume high entropy always means packing; check for compressed assets, crypto tables, or embedded media.
- Do not skip recording the SHA-256 before unpacking or copying the file.
