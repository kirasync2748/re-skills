---
name: ics-modbus-packet-audit
description: "Use when the user wants to audit passive Modbus TCP or RTU packet captures for unit IDs, function codes, register maps, and anomalous commands."
---

# ICS Modbus Packet Audit

## Overview

Statically audits passive OT/ICS captures containing Modbus TCP (port `502`) or Modbus RTU (serial frames with CRC-16) to inventory master/slave endpoints, unit IDs, function codes, register/coil address ranges, exception responses, and unexpected write activity.

**Tools:** `tshark`, `Wireshark`, `python3`, `xxd`

**Not for:** Active scanning, sending write commands to PLCs/RTUs, or interacting with live industrial control networks.

## Workflow

1. Record the capture `SHA-256`, framing type (`Modbus TCP` MBAP header vs `Modbus RTU` serial), and capture timeframe.
2. Inventory communicating pairs (`client IP` -> `server IP:502` or serial addresses) and `Unit ID`s (`slave ID`s).
3. Parse **MBAP headers** (TCP: 2B Transaction ID, 2B Protocol ID `0x0000`, 2B Length, 1B Unit ID) or **RTU frames** (verify trailing 2B LE CRC-16), then summarize every Function Code (`0x01`–`0x06`, `0x0F`, `0x10`, `0x17`, `0x2B`, and exception codes `FC | 0x80`).
4. Map accessed address ranges separately for Coils (`0x`), Discrete Inputs (`1x`), Input Registers (`3x`), and Holding Registers (`4x`), separating routine polling reads from writes or diagnostic/programming codes.
5. Flag anomalies (multiple unexpected masters, unauthenticated write function codes `0x05`/`0x06`/`0x0F`/`0x10`, exception spikes, or malformed lengths/CRCs) and defang external IPs if applicable.

## Output Format

```markdown
# Modbus Capture Audit: <capture.pcapng>

## Capture Info
- **SHA-256:** `<hash>`
- **Variant / Endpoints:** `<Modbus TCP / RTU>` · `<masters>` -> `<servers>`

## Function Code & Register Inventory
| Unit ID | Func Code | Op Type | Address Range | Count | Exceptions | Note |
| --- | --- | --- | --- | --- | --- | --- |
| `1` | `0x03` | `Read Holding` | `0x0000`–`0x001F` | `<n>` | `0` | Routine poll |
| `1` | `0x06` | `Write Single` | `0x0010` | `<n>` | `<e>` | `<review source>` |

## Notable Observations
- `<anomalous writes, new masters, exception codes, CRC errors>`
```

## Common Pitfalls

- Do not confuse 0-based wire register addresses (`0x0000`) with 1-based PLC documentation notation (`40001`).
- Do not forget Modbus RTU uses **little-endian** CRC-16 while register values and MBAP header fields are **big-endian**.
- Do not assume `FC | 0x80` is a corrupted packet—it signals a Modbus exception response with a 1-byte exception code (e.g., `0x02` Illegal Data Address).
- Do not overlook vendor-specific function codes (`0x41`–`0x48`, `0x64`–`0x6E`) or `0x2B/0x0E` Device Identification reads.
