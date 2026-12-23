---
name: android-dex-manifest-audit
description: "Use when the user wants to audit Android APK/AAB manifests, permissions, exported components, DEX classes, and native library bindings."
---

# Android DEX & Manifest Audit

## Overview

Statically reviews Android APK/AAB archives by decoding `AndroidManifest.xml`, inventorying permissions and exported components, cataloging `classes*.dex` packages, spotting JNI native bridges, and checking signing/resource metadata.

**Tools:** `jadx`, `apktool` (decode only), `aapt2`, `baksmali`, `apksigner`, `unzip`, `strings`

**Not for:** Repackaging/tampering APKs, bypassing Play Integrity/pinning, or inspecting `boot.img` (use `android-boot-vendor-audit`).

## Workflow

1. Record the APK/AAB `SHA-256`, list archive entries (`unzip -l`), and check certificate metadata with `apksigner verify --print-certs`.
2. Decode `AndroidManifest.xml` and extract package name, `minSdk`/`targetSdk`, `uses-permission`, `debuggable`, `allowBackup`, `usesCleartextTraffic`, and `networkSecurityConfig`.
3. Enumerate all `activity`, `service`, `receiver`, and `provider` components that are `exported="true"` (explicitly or via `intent-filter` on older SDK targets).
4. Inspect `classes*.dex` headers (`dex\n035`–`039`), package layout, obfuscation patterns (R8/ProGuard), and `System.loadLibrary` / `native` method declarations linking to `lib/<abi>/*.so`.
5. Check `assets/` and `res/raw/` for embedded configs, secondary DEX/JAR payloads, or web bundles.

## Output Format

```markdown
# Android APK/DEX Audit: <app.apk>

## File Info
- **SHA-256:** `<hash>`
- **Package / Version:** `<pkg>` · `<versionName> (<versionCode>)`
- **SDK:** `min=<n>` · `target=<n>`
- **Flags:** `debuggable=<bool>` · `allowBackup=<bool>` · `cleartext=<bool>`

## Exported Components
| Type | Component | Permission | Intent Filters / Notes |
| --- | --- | --- | --- |
| `activity` | `<class>` | `<perm or none>` | `<action / scheme>` |

## DEX & Native Libraries
| Artifact | Detail | Status |
| --- | --- | --- |
| `classes.dex` | `<class count / obfuscation clue>` | Verified |
| `lib/arm64-v8a/lib<x>.so` | Loaded by `<class>` | Verified |
```

## Common Pitfalls

- Do not stop at `classes.dex`; multi-DEX apps split code across `classes2.dex`, `classes3.dex`, etc.
- Do not miss implicit exports on `targetSdk < 31` where components with an `<intent-filter>` default to exported.
- Do not assume `jadx` decompilation is lossless; verify confusing control flow against `baksmali` output.
- Do not overlook `assets/` or `RegisterNatives` calls inside `JNI_OnLoad` in bundled `.so` files.
