---
name: go-rust-dependency-sbom
description: "Use when the user wants to extract embedded Go buildinfo or Rust cargo-auditable dependency manifests from compiled binaries for SBOM auditing."
---

# Go & Rust Dependency SBOM Recovery

## Overview

Recovers exact compiler versions, module paths, crate names, versions, and build settings embedded directly inside compiled Go binaries (`.go.buildinfo`) and Rust binaries (`.dep-v0` / panic paths / registry strings) without needing source code.

**Tools:** `go version -m`, `readelf`, `cargo-auditable` / `rust-audit`, `strings`, `rabin2`

**Not for:** Reconstructing Go `pclntab` function maps (use `golang-pclntab-recovery`) or Rust vtables/types (use `rust-binary-recovery`).

## Workflow

1. Record the binary `SHA-256` and identify whether it is Go (`Go buildinfo`, `.gopclntab`) or Rust (`rustc`, `/cargo/registry/src/`, `.dep-v0`).
2. For Go binaries, run `go version -m <binary>` (or inspect `.go.buildinfo` / `__go_buildinfo`) to extract Go version, `path`, `mod`, `dep`, and `build` flags (`GOOS`, `GOARCH`, `CGO_ENABLED`, `-ldflags`).
3. For Rust binaries, check first for an embedded `.dep-v0` section (zlib-compressed JSON from `cargo-auditable`) and decode crate names, versions, and dependency kinds.
4. When `.dep-v0` is absent in Rust, harvest `/cargo/registry/src/<hash>/<crate>-<ver>/` and `rustc/<commit-hash>/` strings, marking inferred crate boundaries clearly.
5. Output a clean dependency inventory with exact version strings and note whether each entry came from structured metadata or path strings.

## Output Format

```markdown
# Embedded Dependency SBOM: <binary>

## File Info
- **SHA-256:** `<hash>`
- **Language / Toolchain:** `<Go 1.x / rustc commit>`
- **Metadata Source:** `<go.buildinfo / .dep-v0 / registry path strings>`

## Dependencies
| Package / Crate | Version | Kind / Flags | Confidence |
| --- | --- | --- | --- |
| `<module/crate>` | `<version>` | `<dep / indirect / path>` | Verified / `Inferred` |

## Build Settings
- `<GOOS/GOARCH/CGO_ENABLED or compiler flags>`
```

## Common Pitfalls

- Do not assume all Rust binaries contain `.dep-v0`; only binaries built with `cargo auditable` embed it.
- Do not forget `replace` directives in Go `buildinfo` that remap a dependency path to a local fork or version.
- Do not mistake vendored or dead-code-stripped crate path strings for actively reachable vulnerable code paths without checking xrefs.
- Do not ignore `CGO_ENABLED=1` in Go binaries; native C dependencies will not appear in Go module metadata.
