# re-skills

## Install

```bash
npx skills add kirasync2748/re-skills
```

Or install a single skill:

```bash
npx skills add kirasync2748/re-skills --skill binary-triage-fingerprint
```

Or clone directly:

```bash
git clone https://github.com/kirasync2748/re-skills.git
```

## Overview

Contains 52 unique static reverse-engineering skills under `skills/<slug>/SKILL.md`, routed through 6 role guides in `agents/`:

- [`triage-analyst`](agents/triage-analyst.md) — headers, bytecode containers, strings, dependencies, libc (13 skills)
- [`static-architect`](agents/static-architect.md) — CFGs, structs, language metadata, unwind tables, crypto, diffs (13 skills)
- [`firmware-auditor`](agents/firmware-auditor.md) — flash dumps, filesystems, U-Boot, DTB, UEFI, Cortex-M, RTOS (9 skills)
- [`protocol-analyst`](agents/protocol-analyst.md) — wire frames, schemas, containers, USB/HID, BLE, CAN, ICS (9 skills)
- [`threat-responder`](agents/threat-responder.md) — static malware triage, raw code blobs, RAM dumps, YARA (4 skills)
- [`automation-engineer`](agents/automation-engineer.md) — packers, headless Ghidra, rizin batch, read-only Frida (6 skills; 2 shared with `threat-responder`)

See [`AGENTS.md`](AGENTS.md) for the full routing matrix.

## Validate & Scaffold

```bash
bash scripts/validate-skills.sh
cargo run --manifest-path tools/re-skills-cli/Cargo.toml -- validate
```

