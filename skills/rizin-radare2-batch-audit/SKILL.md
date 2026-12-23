---
name: rizin-radare2-batch-audit
description: "Use when the user wants fast non-interactive rizin or radare2 CLI commands to extract headers, sections, imports, strings, graphs, and disassembly."
---

# Rizin & Radare2 Batch Audit

## Overview

Uses `rizin` / `rz-bin` (or `radare2` / `rabin2`) in quiet, non-interactive batch mode (`-q -c`) with JSON output (`j` suffix) to extract structured binary metadata, imports, strings, call graphs, and targeted function disassembly quickly from the terminal.

**Tools:** `rizin`, `rz-bin`, `rz-asm`, `rz-diff` (or `radare2`, `rabin2`, `radiff2`), `jq`

**Not for:** Running untrusted samples with `-d` debugger mode on the host or using interactive visual mode when structured batch output is needed.

## Workflow

1. Record the binary `SHA-256` and keep the file read-only (never pass write flags `-w` on original evidence).
2. Run fast header/metadata dumps first without full analysis:
   - `rz-bin -I -S -i -E -l -j <binary>` (info, sections, imports, exports, libraries as JSON).
   - `rz-bin -zz -j <binary>` for strings across all sections.
3. Run targeted static analysis with `rizin -q -e scr.color=0 -c "aa; aflj" <binary>` (or `aaa` only on small/medium binaries to avoid long stalls).
4. Extract specific function disassembly (`pdf @ <addr>`), xrefs (`axt @ <addr>`), or decompilation/esop summaries filtered with `jq`.
5. Keep command logs reproducible and tag guessed/auto-renamed symbols (`fcn.*`) as `Inferred`.

## Output Format

````markdown
# Rizin Batch Audit: <binary>

## Context
- **SHA-256:** `<hash>`
- **Tool Version:** `<rizin / r2 version>`

## Batch Commands Executed
```bash
rz-bin -I -S -i -E -l "<binary>"
rizin -q -e scr.color=0 -c "aa; afl ~main; pdf @ main" "<binary>"
```

## Key Findings
| Address | Symbol / Item | Detail | Status |
| --- | --- | --- | --- |
| `0x<addr>` | `<sym>` | `<note>` | Verified / `Inferred` |
````

## Common Pitfalls

- Do not forget `-q` and `scr.color=0` in batch commands; ANSI color codes and interactive prompts break script parsing and `jq`.
- Do not run `aaaa` blindly on multi-megabyte Go/Rust/C++ binaries—it can stall for minutes; start with `rz-bin` and targeted `af @ <addr>` or `aa`.
- Do not pass `-w` (write mode) or `-d` (debug/execute) when performing read-only static triage.
- Do not confuse `rizin` (`rz-bin`, `rz-diff`) command flags with older `radare2` (`rabin2`, `radiff2`) forks when syntax diverges slightly.
