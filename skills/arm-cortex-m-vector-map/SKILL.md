---
name: arm-cortex-m-vector-map
description: "Use when the user wants to find the flash base address, initial SP, Reset_Handler, and interrupt vector table in raw ARM Cortex-M firmware."
---

# ARM Cortex-M Vector Table Map

## Overview

Locates the ARMv6-M/v7-M/v8-M vector table inside raw bare-metal microcontroller dumps, validates the initial Stack Pointer (`SP`) and Thumb exception handlers, infers the true flash load address when absent, and prepares exact loader settings for Ghidra or rizin.

**Tools:** `python3`, `xxd`, `arm-none-eabi-objdump`, `Ghidra`, `rizin`

**Not for:** Bypassing MCU readout protection (`RDP`/`SWD` locks) or Cortex-A Linux kernel analysis.

## Workflow

1. Record the firmware `SHA-256`, file size, and check endianness (almost always little-endian on Cortex-M).
2. Read the first 32-bit word as initial `SP` (should sit inside valid SRAM, e.g., `0x2000xxxx`–`0x200xxxxx`) and subsequent words as handler pointers with the Thumb LSB bit set (`addr & 1 == 1`).
3. If the vector table is offset (e.g., bootloader precedes app), scan aligned offsets (`0x100`/`0x200`/`0x400`) for a valid SRAM `SP` followed by consistent Flash-range odd pointers.
4. Infer the Flash base address (common: `0x08000000` STM32, `0x00000000` nRF/LPC, `0x10000000` RP2040) by checking pointer alignment, table bounds, and literal-pool references inside `Reset_Handler`.
5. Map standard exceptions (`Reset`, `NMI`, `HardFault`, `MemManage`, `BusFault`, `UsageFault`, `SVCall`, `PendSV`, `SysTick`) and note populated vs default-loop external IRQs.

## Output Format

```markdown
# Cortex-M Vector Map: <firmware.bin>

## Context
- **SHA-256:** `<hash>`
- **Inferred Flash Base:** `0x<base>` (`Verified` / `Inferred`)
- **Vector Table Offset:** `0x<off>`
- **Initial SP:** `0x<sp>`

## Core Exception Vectors
| Vector # | Offset | Name | Raw Word | Target (Thumb) | Note |
| --- | --- | --- | --- | --- | --- |
| `0` | `+0x00` | `Initial SP` | `0x<sp>` | `—` | SRAM top |
| `1` | `+0x04` | `Reset_Handler` | `0x<raw>` | `0x<even_addr>` | Entry point |
| `3` | `+0x0C` | `HardFault_Handler` | `0x<raw>` | `0x<even_addr>` | `<loop / handler>` |
```

## Common Pitfalls

- Do not forget Cortex-M vector entries set bit 0 (`+1`) for Thumb state; clear bit 0 (`addr & ~1`) before jumping in a disassembler.
- Do not assume every raw `.bin` starts at `0x00000000`—loading STM32 firmware at `0x0` breaks every literal-pool string and MMIO xref.
- Do not miss vector table relocation (`SCB->VTOR` writes) inside a bootloader jumping into an application image.
- Do not mistake unused IRQ handlers pointing to the same `Default_Handler` infinite loop for custom active drivers.
