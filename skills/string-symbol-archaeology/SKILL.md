---
name: string-symbol-archaeology
description: "Use when the user wants to extract ASCII, UTF-16, and stack strings, demangle symbols, and map cross-references inside a binary."
---

# String & Symbol Archaeology

## Overview

Recovers high-signal strings (ASCII, UTF-16LE/BE, length-prefixed), demangles C++/Rust/Swift symbols, locates source paths and error messages, and anchors those artifacts to exact virtual addresses and code cross-references.

**Tools:** `strings`, `rabin2`, `nm`, `c++filt`, `rustfilt`, `swift-demangle`, `floss`, `Ghidra`

**Not for:** Treating unreferenced strings as proof of executed behavior or fabricating symbol names.

## Workflow

1. Record the binary `SHA-256` and separate read-only data sections (`.rodata`, `.rdata`, `__cstring`, `.data`) from code.
2. Run multi-encoding string extraction: ASCII (`strings -t x -n 6`), UTF-16LE (`strings -e l -t x`), and stack/decoded string scans (`floss --no-static-strings` if needed).
3. Extract and demangle available symbols (`nm -C`, `c++filt`, `rustfilt`, `swift-demangle`), preserving the original mangled name alongside the demangled form.
4. Filter high-signal artifacts: format strings, CLI flags, source file paths, build IDs, error logs, URLs/IPs (defang any suspicious IOCs), and version banners.
5. Map each key string or symbol to its code cross-reference (`xref`) so downstream analysis starts at concrete functions.

## Output Format

```markdown
# String & Symbol Map: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Stripped:** `<yes / partial / no>`

## High-Signal Strings
| File Offset / VA | Encoding | String (Defanged if IOC) | Xref | Status |
| --- | --- | --- | --- | --- |
| `0x<addr>` | `ASCII` / `UTF-16LE` | `<literal>` | `0x<func>` | Verified |

## Key Symbols
| Address | Mangled / Raw | Demangled | Kind |
| --- | --- | --- | --- |
| `0x<addr>` | `<raw>` | `<demangled>` | `<func / global>` |
```

## Common Pitfalls

- Do not forget UTF-16LE strings on Windows binaries and UEFI modules; plain `strings` skips them by default.
- Do not assume Rust/Go strings are null-terminated; they are stored as `(ptr, len)` slices and often concatenate adjacent literals.
- Do not report a string without noting whether it has a code xref or sits inside dead/unused data.
- Do not leave active phishing/C2 URLs or IPs un-defanged in forensic reports.
