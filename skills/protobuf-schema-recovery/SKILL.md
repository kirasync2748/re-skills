---
name: protobuf-schema-recovery
description: "Use when the user wants to decode raw Protocol Buffers wire payloads or recover .proto schemas from embedded descriptor blobs."
---

# Protobuf Schema Recovery

## Overview

Reconstructs `.proto` message structures either from raw binary wire payloads (varints, length-delimited fields, fixed32/64) or from embedded `FileDescriptorProto` blobs compiled into binaries.

**Tools:** `protoc --decode_raw`, `protoscope`, `python3` (`protobuf`), `strings`, `pbtk`

**Not for:** Guessing semantic field names not evidenced by code or descriptors without tagging them `Inferred`.

## Workflow

1. Record the sample/binary `SHA-256` and check whether embedded `FileDescriptorProto` metadata exists (common in Go, C++, Python, gRPC binaries—look for `.proto` filenames and `descriptor` symbols).
2. If raw wire bytes are provided, strip any framing prefix (e.g., 5-byte gRPC header: compression flag + 4-byte BE length) and run `protoc --decode_raw` or `protoscope`.
3. Map each field number and wire type (`0` varint, `1` 64-bit, `2` length-delimited, `5` 32-bit); distinguish UTF-8 strings, nested messages, packed repeated scalars, and raw byte blobs carefully.
4. Cross-reference multiple samples (and binary serialization code if available) to confirm `optional` vs `repeated` fields, `sint` zigzag encoding, and enum values.
5. Output a clean draft `.proto` marking verified descriptor names separately from `Inferred` field names.

## Output Format

````markdown
# Protobuf Recovery: <target>

## Context
- **SHA-256:** `<hash>`
- **Source:** `<embedded descriptor / raw wire bytes>`

## Reconstructed Schema
```proto
syntax = "proto3";

message RootMessage {
  uint32 field_1 = 1;      // Verified / Inferred
  string field_2 = 2;      // UTF-8 observed across <N> samples
  bytes payload = 3;       // Inferred
}
```

## Field Notes
| Field # | Wire Type | Observed Values | Status |
| --- | --- | --- | --- |
| `1` | `varint (0)` | `<examples>` | Verified / `Inferred` |
````

## Common Pitfalls

- Do not forget that wire type `2` (length-delimited) is ambiguous between `string`, `bytes`, nested `message`, and packed repeated scalars.
- Do not miss the 5-byte gRPC framing prefix or 4-byte/varint length prefix wrapping a protobuf payload in TCP streams.
- Do not confuse zigzag-encoded `sint32`/`sint64` values with large unsigned integers.
- Do not assume omitted fields do not exist—`proto3` skips default values (`0`, `""`, `false`) on the wire.
