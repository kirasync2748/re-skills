---
name: patch-diff-audit
description: "Use when the user wants to diff two versions of a binary to pinpoint changed functions, added bounds checks, and security patch deltas."
---

# Binary Patch Diff Audit

## Overview

Compares an older (`base`) and newer (`patched`) build of the same executable or library to isolate modified functions, newly added validation checks, changed constants, or updated dependencies without source code.

**Tools:** `BinDiff`, `Diaphora`, `Ghidra` (Version Tracking), `radiff2`, `readelf`, `objdump`, `strings`

**Not for:** Developing weaponized exploits from vulnerability patches or comparing unrelated binaries.

## Workflow

1. Record `SHA-256`, file size, version strings, and arch for both `old` (base) and `new` (patched) binaries; confirm matching format/compiler settings to minimize noise.
2. Run a quick metadata delta first: sections, imports/exports, linked library versions, and added/removed strings.
3. Match functions using graph/instruction hashing (`Diaphora`, `BinDiff`, `radiff2 -C`, Ghidra Version Tracking) and sort unmatched/partially matched pairs by similarity score.
4. Inspect changed basic blocks in each low-similarity function for concrete logic deltas: added bounds/null checks, integer overflow guards, changed buffer sizes, or new error paths.
5. Tag inferred root causes as `Inferred` and note noise introduced by compiler upgrades, LTO, or inlining shifts.

## Output Format

```markdown
# Patch Diff Audit: <component>

## Inputs
- **Base (`old`):** `<file>` · SHA-256 `<hash_old>`
- **Patched (`new`):** `<file>` · SHA-256 `<hash_new>`
- **Metadata Delta:** `<imports / strings / version changes>`

## Changed Functions
| Old VA | New VA | Function | Similarity | Behavioral Delta | Status |
| --- | --- | --- | --- | --- | --- |
| `0x<old>` | `0x<new>` | `<name>` | `<0.xx>` | `<added length check / error branch>` | Verified / `Inferred` |

## Unmatched / New Functions
- `0x<new>` — `<symbol or Inferred purpose>`
```

## Common Pitfalls

- Do not assume every low-similarity function is a security fix; compiler flags, PGO, or struct layout tweaks cause cascading instruction diffs.
- Do not ignore trivial 1–2 instruction changes (e.g., `<` to `<=`, `unsigned` vs `signed` branch opcode, or extra `free` = `NULL`).
- Do not skip checking removed/added imports (e.g., replacing `strcpy` with `strlcpy` or adding a validation helper).
- Do not diff binaries compiled for different optimization levels or architectures without accounting for inlining differences.
