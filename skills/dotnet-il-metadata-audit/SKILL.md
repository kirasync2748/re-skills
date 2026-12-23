---
name: dotnet-il-metadata-audit
description: "Use when the user wants to inspect .NET CLR assemblies, metadata tables, MSIL methods, P/Invoke imports, resources, and obfuscation clues."
---

# .NET IL & Metadata Audit

## Overview

Inspects managed .NET assemblies (PE files with a CLR header) to map namespaces, types, MSIL methods, embedded resources, P/Invoke native calls, assembly references, and obfuscator artifacts without loading or executing the assembly.

**Tools:** `ilspycmd`, `monodis`, `dnfile`, `pefile`, `strings`

**Not for:** Executing suspicious assemblies or bypassing commercial licensing/DRM checks.

## Workflow

1. Record the `SHA-256` and confirm the PE contains a non-zero `IMAGE_DIRECTORY_ENTRY_COM_DESCRIPTOR` (CLR header).
2. Read the CLR metadata header (`BSJB`) for runtime version (`v2.0.50727`, `v4.0.30319`), streams (`#~`, `#Strings`, `#US`, `#GUID`, `#Blob`), and `Module`/`Assembly` names.
3. Enumerate `AssemblyRef`, `TypeDef`, `MethodDef`, and `ImplMap` (P/Invoke) entries to spot native DLL calls and key entry points (`Main`, module `.cctor`).
4. Inspect manifest resources (`ManifestResource`) and the `#US` user string heap for configs, encrypted blobs, or secondary assemblies.
5. Note obfuscation/packer traits (ConfuserEx, Reactor, unprintable identifiers, anti-tamper `.cctor`, dynamic `Assembly.Load` calls) without executing code.

## Output Format

```markdown
# .NET Metadata Audit: <assembly.exe|dll>

## File Info
- **SHA-256:** `<hash>`
- **CLR / Runtime:** `<version>` · `<AnyCPU/x86/x64>`
- **Module / Entry:** `<module>` · `<token / method>`
- **Obfuscation Clues:** `<none / indicator>` (`Verified` / `Inferred`)

## P/Invoke & Notable Refs
| Native DLL / Assembly | Member | Token | Note |
| --- | --- | --- | --- |
| `<dll>` | `<method>` | `0x06<xxxx>` | `<capability>` |

## Embedded Resources & Streams
| Resource / Stream | Offset / Size | Note |
| --- | --- | --- |
| `<name>` | `<bytes>` | `<format / entropy>` |
```

## Common Pitfalls

- Do not overlook module constructors (`<Module>::.cctor`), which run before `Main` and often initialize decrypted strings or hooks.
- Do not miss single-file .NET Core/5+ bundles that wrap managed DLLs inside a native host executable overlay.
- Do not rely solely on decompiler C# output when control-flow obfuscation is present; inspect raw MSIL (`monodis` / IL view).
- Do not load untrusted assemblies into PowerShell or `Reflection.Assembly.Load` to inspect metadata.
