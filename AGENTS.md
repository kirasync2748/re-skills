# AGENTS.md

Routing guide for AI coding assistants working inside `kirasync2748/re-skills`.

## Rules

- Keep each workflow inside its own `skills/<slug>/SKILL.md`.
- Load only the skill matching the user's current artifact and question.
- Cite real SHA-256 hashes, addresses, offsets, and tool output. Tag guessed names as `Inferred`.

## Role Map

| Role | Focus | Assigned Skills |
| --- | --- | --- |
| [`triage-analyst`](agents/triage-analyst.md) | Headers, bytecode containers, strings, dependencies, libc | `binary-triage-fingerprint`, `elf-dynamic-linking-audit`, `pe-import-export-resource`, `macho-load-commands-audit`, `wasm-module-dissection`, `android-dex-manifest-audit`, `dotnet-il-metadata-audit`, `jvm-bytecode-jar-audit`, `python-pyc-bytecode-audit`, `lua-luac-bytecode-audit`, `string-symbol-archaeology`, `go-rust-dependency-sbom`, `stripped-libc-runtime-id` |
| [`static-architect`](agents/static-architect.md) | Language recovery, CFGs, structs, unwind, crypto, diffs | `static-control-flow-map`, `abi-struct-reconstructor`, `rust-binary-recovery`, `golang-pclntab-recovery`, `cpp-rtti-vtable-hierarchy`, `swift-metadata-type-recovery`, `objc-selector-class-dump`, `exception-unwind-table-map`, `tls-global-state-mapping`, `indirect-call-table-audit`, `static-crypto-constant-id`, `obfuscation-cff-classifier`, `patch-diff-audit` |
| [`firmware-auditor`](agents/firmware-auditor.md) | Embedded images, bootloaders, DTB, UEFI, Cortex-M, RTOS | `firmware-filesystem-archaeology`, `uboot-bootloader-image-map`, `device-tree-dtb-audit`, `arm-cortex-m-vector-map`, `svd-mmio-register-map`, `rtos-task-table-recovery`, `uefi-firmware-volume-audit`, `android-boot-vendor-audit`, `spi-nand-flash-layout` |
| [`protocol-analyst`](agents/protocol-analyst.md) | Wire frames, schemas, archives, USB/HID, BLE, CAN, ICS | `protocol-frame-dissector`, `protobuf-schema-recovery`, `flatbuffers-capnp-recovery`, `custom-container-format-map`, `compression-stream-identifier`, `usb-hid-descriptor-audit`, `ble-gatt-capture-mapper`, `can-bus-frame-decoder`, `ics-modbus-packet-audit` |
| [`threat-responder`](agents/threat-responder.md) | Static malware triage, raw code forensics, RAM, YARA | `malware-forensics-ioc`, `position-independent-blob-triage`, `yara-signature-engineering`, `memory-dump-artifact-triage` |
| [`automation-engineer`](agents/automation-engineer.md) | Unpacking wrappers, Ghidra/rizin batch, Frida read-only | `packer-stub-fingerprint`, `ghidra-headless-batch-notes`, `rizin-radare2-batch-audit`, `frida-defensive-api-trace` |
