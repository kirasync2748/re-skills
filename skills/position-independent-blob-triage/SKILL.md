---
name: position-independent-blob-triage
description: "Use when the user wants to disassemble and triage raw headerless shellcode or position-independent code blobs without executing them."
---

# Position-Independent Blob Triage

## Overview

Safely analyzes raw, headerless machine-code blobs (injected regions, extracted payload chunks, exploit/loader fragments) statically by fingerprinting CPU architecture, locating PIC base-discovery idioms, decoding API hashes or inline strings, and summarizing behavior.

**Tools:** `objdump`, `ndisasm`, `rz-asm`, `Ghidra`, `speakeasy` (not for host exec), `python3`

**Not for:** Executing untrusted raw code blobs on the host machine or authoring shellcode/exploits.

## Workflow

1. Compute the blob `SHA-256`, file size, entropy profile, and check for trailing/embedded config bytes or XOR-masked tails.
2. Identify CPU architecture and bitness (`x86`, `x64`, `ARM`, `Thumb`, `ARM64`, `MIPS`) by testing candidate prologues and PIC patterns:
   - x86/x64: `call $+5; pop reg`, `jmp/call` pop-ret, `fs:[0x30]` / `gs:[0x60]` PEB walks.
   - ARM/ARM64: `adr`/`adrp` PC-relative loads, syscall stubs (`svc #0`).
3. Disassemble linearly from `0x00` (and any alternate entry offset) without executing; watch for self-decoding XOR/ROL loops before readable payload instructions.
4. Identify dynamic API resolution (e.g., ROR13/CRC32/DJB2 hash walks over `PEB->Ldr->InMemoryOrderModuleList`) and inline stack/chunk strings.
5. Output verified instructions, offset-anchored behavior notes, and any defanged extracted IOCs (`hxxp`, `[.]`).

## Output Format

```markdown
# Raw Code Blob Triage: <blob.bin>

## Blob Info
- **SHA-256:** `<hash>`
- **Size / Entropy:** `<bytes>` · `H=<entropy>`
- **Detected Arch / Mode:** `<x86/x64/ARM/Thumb>` (`Verified` / `Inferred`)
- **Entry Offset:** `0x<off>`

## Code Flow & Markers
| Offset | Bytes / Instruction | Behavior / Note | Status |
| --- | --- | --- | --- |
| `0x0000` | `<insn>` | `<PIC / PEB walk / decode loop>` | Verified |
| `0x<off>` | `0x<hash>` | `<resolved API hash if known>` | `Inferred` |

## Defanged Extracted Artifacts
- `<URL/IP/path/mutex defanged, or none>`
```

## Common Pitfalls

- Do not assume every raw blob starts executing at offset `0x00`; headers, keys, or padding often sit before the real stub.
- Do not confuse `x86` (32-bit) and `x64` (64-bit) disassembly—REX prefixes (`0x48`–`0x4F`) become `dec`/`inc` in 32-bit mode.
- Do not forget that a short decoding stub at the start of the blob may hide high-entropy encoded bytes behind it.
- Do not run raw blobs directly with `mmap` + function pointer or test harness on a production/host workstation.
