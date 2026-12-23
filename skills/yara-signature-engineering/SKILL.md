---
name: yara-signature-engineering
description: "Use when the user wants to draft, tighten, and validate high-signal YARA rules from static binary artifacts with low false positives."
---

# YARA Signature Engineering

## Overview

Builds durable, readable, low-false-positive YARA rules anchored on unique code sequences, structured metadata, and distinctive string clusters—never brittle single strings or volatile timestamps—and validates performance against goodware corpora.

**Tools:** `yara`, `yarac`, `strings`, `objdump`, `rabin2`, `python3`

**Not for:** Signatures relying solely on full-file hashes (use IOC lists) or unverified guessed bytes.

## Workflow

1. Record the target sample set `SHA-256` hashes and verify every candidate string/byte sequence directly inside the file bytes.
2. Prefer **resilient anchors**:
   - Unique instruction byte patterns with wildcards (`??`) over volatile stack offsets, jump displacements, or absolute addresses.
   - Distinct multi-string clusters (error messages, custom format tokens, mutex patterns) combining ASCII and `wide` (UTF-16LE) as needed.
   - Structural guards (`uint16(0) == 0x5A4D`, `filesize < 5MB`, section checks) early in `condition` for speed.
3. Avoid weak/noisy triggers: compiler boilerplate (`__libc_start_main`), generic Win32 API names alone, short `<6B` strings, or unanchored regexes (`.*`).
4. Populate clean `meta` (`description`, `author`, `date`, `reference`, `sample_sha256`, `confidence`) and explicit `condition` thresholds (e.g., `2 of ($s*) and $code1`).
5. Compile with `yarac` to check syntax/warnings, test match hits on the target sample(s), and run false-positive checks against clean system binaries (`/usr/bin`, Windows `System32` copies).

## Output Format

````markdown
# YARA Rule: <rule_name>

## Rule
```yara
rule <family_or_artifact_name> {
    meta:
        description = "<concise detection goal>"
        date = "<YYYY-MM-DD>"
        sample_sha256 = "<hash>"
        status = "draft"

    strings:
        $s1 = "<verified unique string>" ascii wide
        $s2 = "<verified unique string>" ascii
        $c1 = { 48 8B ?? ?? ?? ?? ?? 85 C0 74 ?? }

    condition:
        (uint16(0) == 0x5A4D or uint32(0) == 0x464C457F) and
        filesize < 10MB and
        ($c1 or all of ($s*))
}
```

## Validation Notes
- **Syntax (`yarac`):** `<PASS / warnings>`
- **True Positives:** `<matched N/N samples>`
- **False Positive Corpus:** `<0/M hits on clean baseline>`
````

## Common Pitfalls

- Do not forget `wide` for UTF-16LE strings inside Windows PE or .NET binaries.
- Do not include unmasked relative call/RIP-relative offsets inside opcode patterns; they break on minor recompiles.
- Do not write unbounded `.*` regexes or slow wildcards (`[0-9999]`) that stall scanning engines.
- Do not deploy a rule to production without testing against a representative clean binary corpus.
