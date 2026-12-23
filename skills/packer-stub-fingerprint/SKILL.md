---
name: packer-stub-fingerprint
description: "Use when the user wants to identify packers, crypters, installers, or app wrappers (UPX, PyInstaller, NSIS, ASAR, SFX) before static reversing."
---

# Packer & Stub Fingerprint

## Overview

Detects compression packers (`UPX`, `MPRESS`), installer/bundler wrappers (`PyInstaller`, `NSIS`, `Inno Setup`, `Electron ASAR`, `7z SFX`, `Nuitka`), and custom unpacker stubs using section signatures, entropy spikes, and minimal import tables—then selects the safe static unpacking path.

**Tools:** `diec`, `upx -t -l`, `pyinstxtractor`, `7z l`, `asar list`, `binwalk`, `pefile`, `readelf`

**Not for:** Executing unknown packed binaries to dump memory on a host, or bypassing commercial DRM/anti-tamper protections.

## Workflow

1. Record the wrapped file `SHA-256`, container type, section entropy values, and import count (very few imports like `LoadLibrary`/`GetProcAddress`/`VirtualProtect` often indicate a loader stub).
2. Check classic wrapper markers:
   - `UPX`: section names `UPX0`/`UPX1`, `UPX!` magic; verify read-only with `upx -t` and unpack a **copy** with `upx -d`.
   - `PyInstaller`: `MEI\x0c\x0b\x0a\x0b\x0e` cookie in overlay/section (`pyinstxtractor`).
   - `NSIS` / `Inno` / `SFX`: overlay headers (`NullsoftInst`, `Inno Setup`, `7z\xBC\xAF\x27\x1C`).
   - `Electron ASAR`: `resources/app.asar` JSON header + packed JS files.
3. For custom packer stubs, inspect entry-point disassembly statically to document section permissions (`RWE`), size discrepancies (`VirtualSize >> SizeOfRawData`), and self-modifying loops without executing.
4. Always unpack into a separate isolated directory and compute the **new SHA-256** of every extracted inner artifact before handing off to triage or static analysis skills.

## Output Format

```markdown
# Packer / Wrapper Fingerprint: <file>

## File Info
- **SHA-256:** `<hash>`
- **Detected Wrapper / Packer:** `<UPX / PyInstaller / NSIS / ASAR / Custom Stub>` (`Verified` / `Inferred`)
- **Entropy / Import Clue:** `<e.g., .text H=7.92, 6 imports>`

## Unpacked Artifacts (If Safely Extracted)
| Path / Slice | Format | Size | SHA-256 | Recommended Next Skill |
| --- | --- | --- | --- | --- |
| `<inner file>` | `<PE/ELF/.pyc/JS>` | `<bytes>` | `<hash>` | `<skill-slug>` |
```

## Common Pitfalls

- Do not run a disassembler or Ghidra deep analysis straight on a `UPX`- or `PyInstaller`-wrapped binary; unpack the wrapper copy first.
- Do not trust renamed `UPX0`/`UPX1` sections blindly—modified UPX binaries may scrub magic strings while keeping the stub structure.
- Do not execute `NSIS`/`Inno`/SFX installers to extract contents; inspect/extract statically with `7z` or `innoextract`.
- Do not overwrite the original packed sample—keep both packed and unpacked SHA-256 hashes in your notes.
