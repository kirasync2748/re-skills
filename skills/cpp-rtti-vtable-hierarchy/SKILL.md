---
name: cpp-rtti-vtable-hierarchy
description: "Use when the user wants to reconstruct C++ class hierarchies, RTTI typeinfo, vtables, and virtual method overrides from ELF or PE binaries."
---

# C++ RTTI & Vtable Hierarchy Recovery

## Overview

Maps C++ virtual method tables, Run-Time Type Information (`RTTI`), single/multiple inheritance chains, and pure-virtual/destructor slots in both Itanium ABI (Linux/macOS GCC/Clang) and MSVC ABI (Windows) binaries.

**Tools:** `Ghidra`, `objdump`, `readelf`, `nm`, `c++filt`, `undname`

**Not for:** General C struct field recovery without C++ virtual dispatch (use `abi-struct-reconstructor`).

## Workflow

1. Record `SHA-256`, compiler/ABI (Itanium C++ ABI vs MSVC x86/x64), and pointer width.
2. Under Itanium ABI, locate vtables in `.data.rel.ro`/`.rodata` where slot `-2` holds `offset_to_top`, slot `-1` points to `typeinfo` (`__class_type_info`, `__si_class_type_info`, `__vmi_class_type_info`), and slot `0+` holds virtual functions.
3. Under MSVC ABI, locate `CompleteObjectLocator` (`COL`) right before slot `0`, linking to `TypeDescriptor` (`.?AV...@@` mangled names) and `ClassHierarchyDescriptor` / `BaseClassArray`.
4. Demangle every discovered class name, map inheritance edges and `offset_to_top` thunks for multiple inheritance, and record each vtable slot target.
5. Cross-reference constructors/destructors writing the vtable pointer into `[this + 0x00]` (or secondary base offsets) to confirm dynamic vs base classes.

## Output Format

````markdown
# C++ Hierarchy Map: <binary>

## Context
- **SHA-256:** `<hash>`
- **C++ ABI:** `<Itanium / MSVC x64 / MSVC x86>`

## Class Inheritance
```mermaid
flowchart TD
    Base["Base (vtable 0x<addr>)"] --> Derived["Derived (vtable 0x<addr>)"]
```

## Vtable Slots
| Class | Vtable VA | Slot | Offset | Target VA | Symbol / Note |
| --- | --- | --- | --- | --- | --- |
| `<Derived>` | `0x<vtbl>` | `0` | `+0x00` | `0x<fn>` | `<dtor / method>` |
````

## Common Pitfalls

- Do not point the struct vtable pointer at `offset_to_top`; constructors store the address of virtual slot `0` (after the RTTI prefix).
- Do not forget multiple inheritance produces secondary vtables with negative `offset_to_top` values and `non-virtual thunk` wrappers.
- Do not assume MSVC `TypeDescriptor` RVAs match 32-bit absolute pointers; on MSVC x64 `CompleteObjectLocator` stores RVAs relative to image base (`signature == 1`).
- Do not overlook stripped RTTI (`-fno-rtti`) binaries where you must infer hierarchies strictly from constructor vtable writes.
