---
name: lua-luac-bytecode-audit
description: "Use when the user wants to inspect compiled Lua .luac or LuaJIT bytecode headers, constants, upvalues, prototypes, and opcodes."
---

# Lua & LuaJIT Bytecode Audit

## Overview

Profiles compiled Lua 5.1–5.4 (`.luac`) and LuaJIT chunks statically to determine VM version, endianness, numeric widths, embedded source names, constant pools, nested function prototypes, and instruction listings.

**Tools:** `luac -l -p`, `unluac`, `luajit -bl`, `xxd`, `strings`

**Not for:** Executing untrusted Lua bytecode inside a host Lua VM or modifying game/firmware scripts.

## Workflow

1. Record the `SHA-256` and check the chunk header magic: `\x1bLua` (standard Lua) or `\x1bLJ` (LuaJIT).
2. For standard Lua, read version byte (`0x51`–`0x54`), format byte, endianness (5.1/5.2), `LUAC_DATA` integrity bytes (5.3+), and `int`/`size_t`/`Instruction`/`lua_Number` sizes.
3. For LuaJIT, read version byte (`0x01`/`0x02`) and header flags (big-endian, stripped debug info, FFI usage, FR2).
4. List prototypes, parameter counts, upvalues, local names (if not stripped), and constant tables (`strings`, `numbers`, `booleans`) with `luac -l -p` or `luajit -bl`.
5. Note custom opcode remappings (common in embedded devices and games) before trusting any off-the-shelf decompiler.

## Output Format

```markdown
# Lua Bytecode Audit: <chunk.luac>

## Header Info
- **SHA-256:** `<hash>`
- **Signature / Version:** `<Lua 5.x / LuaJIT v2>`
- **Format:** `<endian> · int=<n>B · size_t=<n>B · num=<n>B`
- **Debug Info:** `<present / stripped>`

## Prototypes & Constants
| Proto | Source / Lines | Params / Upvals | Notable Constants |
| --- | --- | --- | --- |
| `<main>` | `<src:1-N>` | `<p>/<u>` | `<strings / keys>` |

## Findings
| Proto / PC | Instruction | Note | Status |
| --- | --- | --- | --- |
| `main[001]` | `<OP>` | `<behavior>` | Verified |
```

## Common Pitfalls

- Do not assume standard Lua 5.1/5.3 opcode ordering on embedded firmware or games; vendors frequently shuffle opcode IDs or XOR string constants.
- Do not feed LuaJIT (`\x1bLJ`) chunks to standard `luac` or `unluac`; they use completely different bytecode formats.
- Do not overlook stripped chunks (`\x1bLJ` flag `0x02`) where source names and local variable names are absent.
- Do not assume `size_t` or `lua_Number` matches the host OS when inspecting 32-bit router/IoT chunks on a 64-bit workstation.
