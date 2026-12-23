---
name: svd-mmio-register-map
description: "Use when the user wants to map bare-metal MMIO peripheral addresses and bitfield accesses back to vendor SVD register definitions."
---

# SVD & MMIO Register Map

## Overview

Correlates raw peripheral base loads/stores (`0x40000000+`, `0xE000E000+`, SoC MMIO windows) in embedded firmware disassembly against CMSIS-SVD XML definitions or reference manuals so hardware init code becomes self-explanatory.

**Tools:** `Ghidra` (SVD loader), `python3` (`cmsis-svd`), `arm-none-eabi-objdump`, `rg`

**Not for:** Guessing undocumented SoC register bits without citing the datasheet/SVD or modifying live hardware registers.

## Workflow

1. Confirm the exact MCU/SoC part number from package markings, ROM strings, or device tree, and pick the matching `.svd` file (record its version/source).
2. Identify firmware MMIO windows (`0x40000000`–`0x5FFFFFFF` peripherals, `0xE0000000`–`0xE00FFFFF` Cortex-M PPB/NVIC/SCB/SysTick).
3. Collect all disassembly reads/writes targeting constant MMIO addresses, noting access width (`byte`/`half`/`word`) and exact immediate masks/shifts.
4. Resolve each address to `<PERIPHERAL>.<REGISTER>` and decode written bitfields (`enable`, `baud/prescaler`, `DMA`, `IRQ enable`, `clock gate`).
5. Summarize hardware initialization sequences per peripheral and flag any accesses not covered by the loaded SVD as `Inferred` or vendor-undocumented.

## Output Format

```markdown
# MMIO Register Map: <firmware>

## Context
- **SHA-256:** `<hash>`
- **MCU / SVD Source:** `<part_number>` · `<file.svd>`

## Peripheral Accesses
| Address | Peripheral.Register | Width | Op / Mask / Value | Seen In | Decoded Effect |
| --- | --- | --- | --- | --- | --- |
| `0x<addr>` | `<USART1.CR1>` | `32b` | `W 0x<val>` | `0x<fn>` | `<bitfield meaning>` |
```

## Common Pitfalls

- Do not load an SVD for the wrong silicon revision or sub-family; register offsets and bit positions often shift between variants (e.g., STM32F1 vs F4 vs H7).
- Do not forget Cortex-M bit-band alias regions (`0x42000000`–`0x43FFFFFF`) which map single bits back to base peripheral registers.
- Do not ignore read-modify-write sequences (`ldr`, `orr`/`bic`, `str`) vs write-1-to-clear (`W1C`) status registers.
- Do not overlook `volatile` ordering requirements when summarizing DMA or clock stabilization wait loops.
