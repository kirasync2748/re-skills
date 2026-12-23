---
name: frida-defensive-api-trace
description: "Use when the user wants read-only Frida scripts to observe API calls, arguments, and buffers on authorized test binaries without mutating behavior."
---

# Frida Defensive API Trace

## Overview

Writes concise, strictly **read-only** Frida instrumentation scripts for authorized lab/test applications to log exported function calls, native/ObjC/Java arguments, return values, and short memory previews—without altering return values, disabling security checks, or hooking unauthorized targets.

**Tools:** `frida`, `frida-trace`, `frida-ps`, `python3`

**Not for:** Bypassing TLS pinning/root/jailbreak checks, cheating, patching runtime logic, or attaching to untrusted malware on a host machine.

## Workflow

1. Confirm authorization, exact target process/binary (`SHA-256`), platform (`Linux`, `macOS`, `Android`, `Windows`), and test-lab isolation.
2. Locate the target symbol/export (`Module.findExportByName`) or compute runtime address from **ASLR-adjusted module base + static RVA** (`mod.base.add(0xRVA)`).
3. Attach read-only `Interceptor.attach` hooks logging `onEnter` arguments and `onLeave` return values (never overwrite `args[i]` or call `retval.replace(...)`).
4. Guard memory reads (`try/catch`, bounded `hexdump` length) so invalid pointers or unmapped buffers do not crash the observed process.
5. Output timestamped trace summaries distinguishing observed runtime values from static assumptions (`Inferred`).

## Output Format

````markdown
# Frida Read-Only Trace Plan: <app / module>

## Target Context
- **SHA-256:** `<hash>`
- **Authorized Lab Target:** `<process / package>` (`<arch / OS>`)
- **Hook Mode:** Read-only (`Interceptor.attach`, no mutations)

## Trace Script
```javascript
const mod = Process.getModuleByName("<module_name>");
const target = mod.base.add(0x0000); // static RVA adjusted for ASLR

Interceptor.attach(target, {
  onEnter(args) {
    console.log(`[enter] fn(arg0=${args[0]}, arg1=${args[1]})`);
  },
  onLeave(retval) {
    console.log(`[leave] ret=${retval}`);
  },
});
```

## Observed Calls Summary
| Timestamp / Seq | Symbol / RVA | Key Args (Sanitized) | Return | Note |
| --- | --- | --- | --- | --- |
| `1` | `<mod>+0x<rva>` | `<arg summary>` | `0x<ret>` | Verified |
````

## Common Pitfalls

- Do not hardcode static virtual addresses from Ghidra/objdump directly in Frida—always add the RVA to `Process.getModuleByName(name).base` to account for ASLR.
- Do not forget to avoid calling `retval.replace()` or mutating input buffers during defensive read-only tracing.
- Do not run unbounded `readCString()` or huge `hexdump()` calls on unverified pointers inside hot loops; cap length and wrap in `try/catch`.
- Do not attach Frida to production hosts, third-party apps without permission, or unisolated malware samples.
