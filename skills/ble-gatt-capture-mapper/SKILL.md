---
name: ble-gatt-capture-mapper
description: "Use when the user wants to map Bluetooth Low Energy (BLE) captures, advertising payloads, GATT services, characteristics, and ATT transactions."
---

# BLE & GATT Capture Mapper

## Overview

Documents Bluetooth Low Energy device behavior from `btsnoop_hci.log` or `.pcapng` captures—advertising data, connection parameters, discovered GATT services/characteristics/CCCDs, and decoded ATT reads, writes, and notifications.

**Tools:** `tshark`, `Wireshark`, `python3`, `strings`

**Not for:** Jamming, spoofing, unauthorized interception, or bypassing BLE pairing/encryption on devices you do not own.

## Workflow

1. Record the capture `SHA-256` and identify device addresses (distinguishing public vs random static/resolvable private addresses), advertising names, and manufacturer-specific data (`AD Type 0xFF`).
2. Extract ATT/GATT discovery responses (`Read By Group Type`, `Read By Type`, `Find Information`) to build the full handle-to-UUID table of primary services, characteristics, properties (`Read`, `Write`, `Write No Resp`, `Notify`, `Indicate`), and `CCCD` (`0x2902`) descriptors.
3. Map every `Write Request`, `Write Command`, `Read Response`, and `Handle Value Notification/Indication` onto its characteristic handle and UUID.
4. Compare multiple command/response payloads on custom 128-bit UUIDs to isolate framing, sequence numbers, lengths, and checksums (hand off to `protocol-frame-dissector`).
5. Note pairing/MTU exchange events (`Exchange MTU`) and link-layer encryption boundaries (unencrypted vs encrypted frames missing from capture).

## Output Format

```markdown
# BLE GATT Capture Map: <capture.pcapng|btsnoop>

## Capture Info
- **SHA-256:** `<hash>`
- **Peripheral Name / Addr:** `<name>` · `<addr> (<public/random>)`
- **ATT MTU:** `<bytes>`

## GATT Table
| Handle | UUID | Type / Properties | Observed Traffic Summary |
| --- | --- | --- | --- |
| `0x0010` | `0x180F` | Service (`Battery`) | Standard |
| `0x0012` | `0x2A19` | Char (`Read, Notify`) | 1-byte percent (`0x00..0x64`) |
| `0x0021` | `<128-bit uuid>` | Char (`Write No Resp`) | `<command framing>` (`Inferred`) |
```

## Common Pitfalls

- Do not assume ATT handles stay identical across firmware versions; always key documentation by `UUID` alongside observed handle.
- Do not forget that a client must write `0x01 0x00` (Notify) or `0x02 0x00` (Indicate) to the `CCCD` (`0x2902`) handle before notifications start flowing.
- Do not confuse `Write Command` (no response, opcode `0x52`) with `Write Request` (acknowledged, opcode `0x12`).
- Do not ignore multi-part notifications split across the negotiated ATT MTU (`MTU - 3` payload bytes per packet).
