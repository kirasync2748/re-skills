---
name: python-pyc-bytecode-audit
description: "Use when the user wants to inspect Python .pyc bytecode files, magic numbers, code objects, constants, imports, and disassembly."
---

# Python .pyc Bytecode Audit

## Overview

Identifies the exact CPython version from a `.pyc` header, safely parses the `marshal` code object without executing it, lists constants/names/imports, and disassembles bytecode instructions to document behavior.

**Tools:** `python3` (`marshal`, `dis`, `struct`), `xdis`, `pydisasm`, `uncompyle6` / `pycdc`

**Not for:** Executing untrusted `.py`/`.pyc` files or importing them with `importlib`.

## Workflow

1. Compute the `.pyc` `SHA-256` and read the first 16 header bytes (magic number, PEP 552 bitfield, timestamp/hash, and source size).
2. Map the 2-byte little-endian magic number to the exact CPython version (use the matching interpreter or `xdis` before unmarshaling).
3. Parse the `marshal` payload starting at offset `0x08` (Python <3.3), `0x0C` (3.3–3.6), or `0x10` (3.7+); never call `exec()` or `eval()` on the code object.
4. Walk recursive `co_consts` code objects to catalog `co_filename`, `co_name`, `co_names`, string/bytes constants, and imports.
5. Disassemble key functions with `dis.dis` (or `xdis`) and verify any decompiler output directly against raw bytecode.

## Output Format

```markdown
# Python Bytecode Audit: <file.pyc>

## Header Info
- **SHA-256:** `<hash>`
- **Magic / Python Version:** `0x<hex>` (`<CPython 3.x>`)
- **PEP 552 Bitfield:** `0x<flags>` (`timestamp` / `hash-based`)
- **Source Filename:** `<co_filename>`

## Code Objects & Imports
| Object | Line | Names / Imports | Notable Constants |
| --- | --- | --- | --- |
| `<module>` | `1` | `<imports>` | `<strings / urls defanged>` |

## Disassembly Highlights
| Offset | Opcode | Arg / Detail | Status |
| --- | --- | --- | --- |
| `<off>` | `<OP>` | `<resolved name/const>` | Verified |
```

## Common Pitfalls

- Do not assume `.pyc` headers are always 16 bytes; older Python 3.3–3.6 used 12 bytes and Python 2.x/3.0–3.2 used 8 bytes.
- Do not use `python3` from a different minor version to `dis.dis` bytecode; opcode tables change across releases.
- Do not run `marshal.loads` directly on hostile, deeply nested files without guarding recursion limits or using `xdis`.
- Do not treat PyInstaller-extracted headerless `.pyc` entries as corrupt; prepend the matching magic/flags bytes on a copy if needed.
