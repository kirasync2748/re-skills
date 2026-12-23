---
name: memory-dump-artifact-triage
description: "Use when the user wants to triage Windows/Linux RAM dumps or process minidumps for processes, injected regions, modules, handles, and defanged IOCs."
---

# Memory Dump Artifact Triage

## Overview

Inspects OS memory images (`raw`, `.mem`, `.dmp`, `hiberfil`, VM snapshots) and process crash minidumps (`.dmp`, core dumps) offline to map running processes, parent-child anomalies, loaded vs unlinked modules, executable private memory (`RWX`), command lines, sockets, and defanged IOCs.

**Tools:** `vol3` (Volatility 3), `strings`, `radare2`/`rizin`, `gdb` (core dumps only, offline), `python3`

**Not for:** Live tampering with running production hosts or trusting volatile strings without tying them to a PID and virtual address.

## Workflow

1. Record the dump `SHA-256`, file size, acquisition timestamp (if known), and confirm OS/kernel build (`windows.info`, `linux.banners`, or minidump header `MDMP`).
2. Enumerate active and exited processes (`pslist`, `psscan`, `pstree`) and inspect `cmdline` arguments, user SIDs/UIDs, and suspicious parent-child chains.
3. Inspect loaded modules (`dlllist` / `maps`), listening/active network sockets (`netscan` / `sockstat`), and executable private/anonymous regions (`malfind` / `vma`).
4. Dump specific suspicious regions or unlinked binaries to an isolated folder for static follow-up (`binary-triage-fingerprint`, `yara-signature-engineering`).
5. Defang every recovered URL, domain, and IP (`hxxp`, `[.]`), tying each finding to exact PID, VAD/VMA range, and plugin output.

## Output Format

```markdown
# Memory Dump Triage: <dump_file>

## Dump Info
- **SHA-256:** `<hash>`
- **OS / Profile:** `<Windows build / Linux kernel / Minidump>`
- **Format / Size:** `<raw / lime / MDMP / ELF core>` · `<bytes>`

## Process & Anomaly Highlights
| PID / PPID | Process | VA / Range | Finding | Evidence Plugin |
| --- | --- | --- | --- | --- |
| `<pid>/<ppid>` | `<name>` | `0x<va>` | `<RWX region / odd parent / unlinked mod>` | `<vol3 plugin>` |

## Network & Defanged IOCs
| PID | Endpoint / Artifact (Defanged) | State / Note |
| --- | --- | --- |
| `<pid>` | `<IP[:port] or hxxp[...]>` | `<ESTABLISHED / memory string>` |
```

## Common Pitfalls

- Do not trust `pslist` alone; cross-check `psscan` / `pstree` to spot unlinked or recently exited processes.
- Do not assume every `RWX` region found by `malfind` is malicious—JIT engines (browsers, .NET CLR, Java, Electron) routinely create `RWX` pages.
- Do not forget Volatility 3 symbol tables (ISF) must match the exact Linux kernel or macOS build; missing symbols cause plugin errors rather than clean empty results.
- Do not leave extracted PE/ELF payloads executable on disk during analysis.
