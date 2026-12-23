---
name: protocol-frame-dissector
description: "Use when the user wants to reverse custom binary wire protocols from packet captures or hex frames into byte-offset specifications."
---

# Protocol Frame Dissector

## Overview

Turns raw hex dumps or `.pcap`/`.pcapng` streams of an undocumented binary protocol into a structured frame layout—sync/magic bytes, header fields, length/endianness, opcodes, payloads, and checksums/CRCs.

**Tools:** `tshark`, `Wireshark`, `python3`, `xxd`, `reveng`

**Not for:** Active fuzzing/injection against live systems or standard schemas handled by `protobuf-schema-recovery` / `flatbuffers-capnp-recovery`.

## Workflow

1. Record the capture `SHA-256`, transport layer (`TCP`, `UDP`, `UART`, `SPI`, `WebSocket`), and separate client-to-server vs server-to-client directions.
2. Line up at least 3–5 related frames (ideally including small keepalives and variable-length payloads) side by side by byte offset.
3. Identify fixed magic/sync bytes, monotonic sequence/counter fields, byte-order of length fields (check whether length includes header/CRC), and opcode/message-type enums.
4. Test suspected checksum/CRC fields (`XOR`, sum mod 256/65536, `CRC-16/32`) across at least three valid frames before documenting the algorithm.
5. Tag speculative field meanings as `Inferred` and note unverified edge cases or reserved bytes.

## Output Format

```markdown
# Protocol Specification: <protocol-name>

## Capture Context
- **SHA-256:** `<hash>`
- **Transport / Endianness:** `<TCP/UDP/UART>` · `<LE / BE>`
- **Frames Compared:** `<count>` (`<dir split>`)

## Frame Layout
| Offset | Size | Field | Observed Values | Status |
| --- | --- | --- | --- | --- |
| `0x00` | `2B` | `magic` | `0xAA 0x55` | Verified |
| `0x02` | `2B` | `payload_len` | `<min>.. <max>` | Verified |
| `0x04` | `1B` | `opcode` | `0x01, 0x02` | `Inferred` |
| `end-2` | `2B` | `crc16` | `<algorithm / scope>` | Verified |
```

## Common Pitfalls

- Do not name a header field from a single packet sample; compare multiple frames with varying lengths and directions.
- Do not forget TCP stream reassembly—one application message can span multiple TCP segments or coalesce back-to-back.
- Do not assume a CRC covers the whole frame; check whether sync bytes and the CRC field itself are excluded.
- Do not overlook padding/alignment bytes or compressed/encrypted inner payloads (`compression-stream-identifier`).
