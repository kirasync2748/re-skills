---
name: jvm-bytecode-jar-audit
description: "Use when the user wants to inspect Java JAR/WAR archives, class file versions, MANIFEST.MF, constant pools, dependencies, and JVM bytecode."
---

# JVM Bytecode & JAR Audit

## Overview

Catalogs Java `.class`, `.jar`, `.war`, and `.ear` archives statically—checking manifests, embedded dependency versions, class major/minor targets, constant pool references, reflection/deserialization sinks, and bytecode disassembly.

**Tools:** `unzip`, `javap`, `cfr`, `jd-cli`, `fernflower`, `strings`

**Not for:** Executing untrusted JARs or building exploits against deserialization gadgets.

## Workflow

1. Compute `SHA-256`, list archive contents (`unzip -l`), and check `META-INF/MANIFEST.MF` for `Main-Class`, `Class-Path`, `Implementation-Version`, and signing files (`*.SF`, `*.RSA`).
2. Verify `.class` magic bytes (`0xCAFEBABE`) and map major versions (e.g., `52` = Java 8, `55` = Java 11, `61` = Java 17, `65` = Java 21).
3. Inventory shaded/bundled libraries (`META-INF/maven/*/pom.properties`, `BOOT-INF/lib/`) for exact dependency versions.
4. Inspect suspicious classes with `javap -c -p -v` to review constant pool strings, `Runtime.exec`, `ProcessBuilder`, `URLClassLoader`, `ObjectInputStream`, or JNI `native` methods.
5. Cross-check decompiler output against `javap` bytecode when synthetic methods, lambdas, or obfuscation confuse source recovery.

## Output Format

```markdown
# JVM / JAR Audit: <artifact.jar>

## File Info
- **SHA-256:** `<hash>`
- **Main-Class:** `<class or none>`
- **Bytecode Target:** `major=<n> (Java <ver>)`
- **Signed:** `<yes/no>`

## Bundled Dependencies
| Artifact | Version | Evidence Path |
| --- | --- | --- |
| `<group:artifact>` | `<version>` | `META-INF/maven/.../pom.properties` |

## Notable Classes & Bytecode Findings
| Class / Method | Offset / Line | Observation | Status |
| --- | --- | --- | --- |
| `<pkg.Class#method>` | `bc+<n>` | `<sink / loader / JNI>` | Verified |
```

## Common Pitfalls

- Do not confuse fat Mach-O binaries with Java class files; check `0xCAFEBABE` followed by valid minor/major versions (Java major >= `45`).
- Do not miss multi-release JARs (`META-INF/versions/<N>/`) that override classes on newer JVMs.
- Do not rely on `MANIFEST.MF` version tags alone when shaded dependencies sit under relocated package names.
- Do not execute `java -jar` on unknown artifacts during static review.
