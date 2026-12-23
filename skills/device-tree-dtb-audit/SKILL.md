---
name: device-tree-dtb-audit
description: "Use when the user wants to decompile Flattened Device Tree (.dtb/.dtbo) blobs to map SoC peripherals, MMIO ranges, IRQs, clocks, and chosen bootargs."
---

# Device Tree (DTB) Audit

## Overview

Converts binary Flattened Device Tree blobs (`.dtb` / `.dtbo`, magic `0xD00DFEED`) back into readable Device Tree Source (`DTS`) to document hardware layout, MMIO base addresses, interrupts, flash partitions, GPIOs, and `/chosen` kernel arguments.

**Tools:** `dtc`, `fdtdump`, `fdtget`, `binwalk`, `strings`

**Not for:** Flashing modified DTBs back to hardware or reversing vendor kernel drivers from disassembly alone.

## Workflow

1. Record the `SHA-256` and confirm the big-endian FDT magic `0xD00DFEED`, `totalsize`, and version (`>= 16`/`17`).
2. Decompile safely to DTS with `dtc -I dtb -O dts -o <out.dts> <input.dtb>` (or inspect read-only with `fdtdump`).
3. Audit `/chosen` (`bootargs`, `stdout-path`, `linux,initrd-start/end`), `/memory`, `/reserved-memory`, and `/aliases`.
4. Catalog peripheral nodes (`compatible`, `reg` base/size, `interrupts`, `clocks`, `status = "okay"`) and any fixed flash partition tables (`fixed-partitions`).
5. Record debug interfaces (`uart`, `jtag`, `spi`, `i2c`, `usb`) and `phandle` cross-references between nodes.

## Output Format

```markdown
# Device Tree Audit: <board.dtb>

## File Info
- **SHA-256:** `<hash>`
- **Model / Compatible:** `<model>` · `<compatible list>`
- **Total Size / FDT Version:** `<bytes>` · `v<n>`

## Memory & Boot Nodes
- **`/chosen/bootargs`:** `<value or none>`
- **`/memory`:** `0x<base>` (size `0x<size>`)

## Peripheral & Partition Map
| Node Path | Compatible | `reg` (Base, Size) | Status / Notes |
| --- | --- | --- | --- |
| `/soc/serial@<addr>` | `<vendor,uart>` | `0x<base>, 0x<sz>` | `okay` · `<irq / console>` |
| `partition@<off>` | `fixed-partitions` | `0x<off>, 0x<sz>` | `<label> (<ro/rw>)` |
```

## Common Pitfalls

- Do not ignore `#address-cells` and `#size-cells` on parent nodes when reading `reg` tuples—they dictate whether addresses/sizes are 32-bit or 64-bit.
- Do not forget `status = "disabled"` nodes; they reflect unused SoC blocks rather than active board peripherals.
- Do not miss Device Tree Overlays (`.dtbo`) or appended DTBs glued directly onto the end of an ARM `zImage`.
- Do not trust placeholder comments or generic names without checking the actual `compatible` string.
