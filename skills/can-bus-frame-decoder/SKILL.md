---
name: can-bus-frame-decoder
description: "Use when the user wants to analyze passive CAN/CAN-FD bus logs, isolate arbitration IDs, detect changing signals, and draft DBC definitions."
---

# CAN Bus Frame Decoder

## Overview

Analyzes passive CAN 2.0A/B and CAN-FD captures (`candump` `.log`, `.asc`, `.blf`, `.pcapng`) to catalog arbitration IDs, transmission periods, rolling counters, checksums, and candidate bit-level signals for documentation or draft `.dbc` files.

**Tools:** `python3` (`python-can`, `cantools`), `tshark`, `can-utils` (offline log analysis)

**Not for:** Injecting frames onto live vehicles or machinery, or tampering with safety-critical automotive buses.

## Workflow

1. Record the log `SHA-256`, bus type (`CAN 2.0A` 11-bit vs `2.0B` 29-bit vs `CAN-FD` up to 64B), frame count, and capture duration.
2. Group frames by arbitration ID (`arb_id`), recording payload length (`DLC`), count, min/max/avg cycle period (`ms`), and byte-level change masks (static vs toggling vs monotonic bytes).
3. Identify likely rolling alive counters (4-bit/8-bit incrementing mod 16/256) and trailing CRC/checksum bytes before hunting for physical signals.
4. Correlate timestamped state logs (e.g., idle vs door-open vs RPM sweep) to isolate candidate bit start, bit length, endianness (Intel LE vs Motorola BE), signedness, scale, and offset.
5. Tag all deduced signal names, units, and scales as `Inferred` unless validated against an official `.dbc` file.

## Output Format

```markdown
# CAN Log Analysis: <capture.log>

## Capture Info
- **SHA-256:** `<hash>`
- **Frame Format / Count:** `<11-bit / 29-bit / FD>` · `<N>` frames · `<duration>s`

## Arbitration ID Summary
| Arb ID | DLC | Count | Period (ms) | Changing Bytes | Candidate Counter / CRC |
| --- | --- | --- | --- | --- | --- |
| `0x<id>` | `8` | `<n>` | `<ms>` | `B0..B7 mask` | `<B6 low nibble / B7>` (`Inferred`) |

## Candidate Signals
| Arb ID | Start Bit | Len | Order | Signed | Scale / Offset | Signal / Status |
| --- | --- | --- | --- | --- | --- | --- |
| `0x<id>` | `<bit>` | `<len>` | `<Intel/Motorola>` | `<u/s>` | `<s, off>` | `<name>` (`Inferred`) |
```

## Common Pitfalls

- Do not assume every changing byte is a sensor value; high-rate periodic frames routinely include rolling alive counters and CRCs.
- Do not confuse Motorola (`big-endian`, forward/sawtooth bit numbering) with Intel (`little-endian`) bit indices when drafting `.dbc` entries.
- Do not ignore `DLC` differences or multiplexed frames where the first byte/nibble selects the layout of the remaining bytes.
- Do not claim causal physical meaning from a single short capture with no reference events.
