---
name: usb-hid-descriptor-audit
description: "Use when the user wants to decode USB device/configuration/HID report descriptors and usbmon/pcap traffic into human-readable report layouts."
---

# USB & HID Descriptor Audit

## Overview

Decodes USB descriptors (`Device`, `Configuration`, `Interface`, `Endpoint`, `String`, `HID Report`) and captured USB packets (`usbmon` / `USBPcap`) to document device identity, vendor-defined control transfers, and bit-level HID report fields.

**Tools:** `tshark`, `lsusb -v`, `hidrd-convert`, `python3`, `xxd`

**Not for:** Crafting BadUSB/HID attack payloads or modifying live device firmware.

## Workflow

1. Record the capture/descriptor `SHA-256` and extract `idVendor`, `idProduct`, `bcdDevice`, device/interface classes (`0x03` HID, `0xFF` vendor-specific), and endpoint directions/transfer types (`Control`, `Interrupt`, `Bulk`, `Isochronous`).
2. Decode HID Report Descriptors (`hidrd-convert -o spec` or manual item parsing) tracking `Usage Page`, `Usage`, `Report ID`, `Report Size`, `Report Count`, `Logical Min/Max`, and `Input`/`Output`/`Feature` tags.
3. Compute exact byte/bit offsets of every field inside each `Report ID` (remembering the 1-byte `Report ID` prefix when present!).
4. Correlate decoded report structures against actual captured `URB_INTERRUPT` or `SET_REPORT`/`GET_REPORT` control transfers.
5. Note vendor-specific (`0xFF00+`) usage pages and bulk/control command opcodes separately as `Inferred` until verified across multiple frames.

## Output Format

```markdown
# USB / HID Descriptor Audit: <device / capture.pcapng>

## Device Info
- **SHA-256:** `<hash>`
- **VID:PID:** `<xxxx:yyyy>` · Class `<0x03 / 0xFF>`
- **Endpoints:** `EP1 IN (Interrupt, 64B)`, `EP2 OUT (Interrupt, 64B)`

## HID Report Map
| Report ID | Direction | Byte/Bit Offset | Size × Count | Usage / Meaning | Status |
| --- | --- | --- | --- | --- | --- |
| `0x01` | `Input` | `byte 1, bit 0` | `1b × 8` | `<buttons / flags>` | Verified |
| `0x02` | `Feature` | `bytes 1..63` | `8b × 63` | `<vendor payload>` | `Inferred` |
```

## Common Pitfalls

- Do not forget HID global items (`Usage Page`, `Report Size`, `Report Count`, `Logical Min/Max`) stay active across subsequent `Input`/`Output`/`Feature` items until changed or popped.
- Do not miss the leading 1-byte `Report ID` on the wire whenever a descriptor defines any `Report ID (0x85)`.
- Do not ignore `SET_REPORT` (`bRequest=0x09`) and `GET_REPORT` (`bRequest=0x01`) control transfers used for configuration and firmware metadata.
- Do not assume little-endian multi-byte report fields are unsigned—check whether `Logical Minimum` is negative.
