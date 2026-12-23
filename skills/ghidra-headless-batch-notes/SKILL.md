---
name: ghidra-headless-batch-notes
description: "Use when the user wants repeatable Ghidra analyzeHeadless commands and safe post-scripts to export functions, strings, xrefs, and decompilation notes."
---

# Ghidra Headless Batch Notes

## Overview

Automates repeatable static triage and inventory exports using Ghidra's `analyzeHeadless` CLI—importing binaries cleanly with explicit processor/base options, running read-only Java/Python post-scripts, and capturing structured markdown/JSON summaries.

**Tools:** `analyzeHeadless` (Ghidra), `python3` / Jython / PyGhidra, `jq`

**Not for:** Running untrusted binaries or blindly trusting decompiler C output without checking raw disassembly.

## Workflow

1. Record the binary `SHA-256`, target architecture/loader, and preferred base address (essential for raw firmware blobs, e.g., `-loader BinaryLoader -processor ARM:LE:32:Cortex -loader-baseAddr 0x08000000`).
2. Create an isolated Ghidra project directory (use `-deleteProject` for ephemeral one-off exports or keep a named project for iterative work; pass `-readOnly` on repeat runs).
3. Disable slow irrelevant analyzers when batching large binaries (or set `-analysisTimeoutPerFile <seconds>`) to keep runs predictable.
4. Run targeted post-scripts (`-postScript`) to export only what the question needs: function list + sizes, imports/exports, high-signal string xrefs, or decompilation of named/flagged addresses.
5. Verify script outputs against `SHA-256` and spot-check key addresses against disassembly; mark script-suggested renames as `Inferred`.

## Output Format

````markdown
# Ghidra Headless Batch Run: <target>

## Run Configuration
- **SHA-256:** `<hash>`
- **Ghidra Version:** `<ver>`
- **Processor / Base:** `<spec>` · `0x<base>`

## Reproducible Command
```bash
analyzeHeadless /tmp/ghidra_proj tmp_proj \
  -import "<binary>" \
  -processor "<lang_id>" \
  -analysisTimeoutPerFile 300 \
  -scriptPath "<scripts_dir>" \
  -postScript "<ExportNotes.java>" "<out.json>" \
  -deleteProject
```

## Export Summary
| Output File | Records | Notable Anchors |
| --- | --- | --- |
| `<out.json>` | `<N funcs, M strings>` | `<0xaddr entries>` |
````

## Common Pitfalls

- Do not forget `-loader BinaryLoader` and `-loader-baseAddr` when importing raw firmware or shellcode; otherwise Ghidra loads at `0x00000000` with broken xrefs.
- Do not pass raw untrusted paths unquoted in shell wrappers or keep persistent project caches inside the git repository.
- Do not run heavy full decompilation across thousands of statically linked libc functions; filter to user address ranges or xref targets first.
- Do not treat unverified Ghidra auto-decompiler types as original source signatures.
