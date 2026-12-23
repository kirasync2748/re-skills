---
name: objc-selector-class-dump
description: "Use when the user wants to dump Objective-C classes, metaclasses, ivars, properties, protocols, categories, and selectors from Mach-O binaries."
---

# Objective-C Selector & Class Dump

## Overview

Extracts the rich runtime interface baked into Objective-C Mach-O binaries—classes, inheritance, instance variables, properties, protocols, categories, method `IMP` addresses, and selector cross-references—even when the binary is stripped.

**Tools:** `otool -ov`, `nm`, `jtool2`, `class-dump` / `dsdump`, `Ghidra`

**Not for:** Pure Swift reflection recovery (use `swift-metadata-type-recovery`) or dynamic runtime swizzling/patching.

## Workflow

1. Record the `SHA-256`, architecture slice, and check for `__objc_classlist`, `__objc_catlist`, `__objc_protolist`, `__objc_selrefs`, and `__objc_classname`.
2. Walk `__objc_classlist` to enumerate every class and metaclass (`ro_data`), recording superclass, instance methods (`-`), class methods (`+`), ivar offsets, and properties.
3. Inspect `__objc_catlist` for categories extending existing system or app classes and `__objc_protolist` for adopted protocols.
4. Note the `IMP` address of each interesting selector and cross-reference `__objc_selrefs` / `objc_msgSend` call sites to trace callers.
5. Flag `load` and `initialize` methods that execute automatically when a class/category is loaded into memory.

## Output Format

```markdown
# Objective-C Class Dump: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Arch / Format:** `<arm64 / x86_64 Mach-O>`
- **Counts:** `<N>` classes · `<M>` categories · `<P>` protocols

## Class & Method Map
| Class : Super | Method / Selector | Type (`+`/`-`) | IMP VA | Note |
| --- | --- | --- | --- | --- |
| `<Cls : NSObject>` | `<sel:arg:>` | `-` | `0x<imp>` | `<summary>` |

## Ivars & Auto-Load Hooks
| Class | Ivar / Hook | Offset / IMP VA |
| --- | --- | --- |
| `<Cls>` | `_<field>` | `+0x<off>` |
```

## Common Pitfalls

- Do not overlook modern ARM64 relative method lists (`method_list_t` flag `0x80000000`) where `name`, `types`, and `imp` are signed 32-bit relative offsets.
- Do not forget `+load` methods inside categories, which execute before `main()` just like class `+load`.
- Do not assume `objc_msgSend` targets are statically unique; multiple classes can share the same selector name.
- Do not confuse small/chained fixup pointers (dyld chained fixups) with broken addresses—mask off top tag bits when reading raw bytes.
