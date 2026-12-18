#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "Usage: bash scripts/new-skill.sh <kebab-case-slug> [\"Skill Title\"]" >&2
  exit 1
fi

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RAW_SLUG="$1"
SLUG="$(printf '%s' "$RAW_SLUG" | tr '[:upper:]' '[:lower:]' | sed -E 's/[[:space:]_]+/-/g; s/[^a-z0-9-]+//g; s/-+/-/g; s/^-|-$//g')"

if [[ -z "$SLUG" ]]; then
  echo "Error: invalid slug." >&2
  exit 1
fi

TITLE="${2:-$(printf '%s' "$SLUG" | tr '-' ' ' | awk '{for(i=1;i<=NF;i++) $i=toupper(substr($i,1,1)) substr($i,2); print}')}"
TARGET_DIR="$ROOT_DIR/skills/$SLUG"
TARGET_FILE="$TARGET_DIR/SKILL.md"

if [[ -e "$TARGET_FILE" ]]; then
  echo "Error: skills/$SLUG/SKILL.md already exists." >&2
  exit 1
fi

mkdir -p "$TARGET_DIR"

cat > "$TARGET_FILE" <<EOF
---
name: ${SLUG}
description: "Use when the user wants to inspect [target] with [tools] and write up a short static report."
---

# ${TITLE}

## Overview

Short note on what this workflow produces and why it matters.

**Tools:** \`Ghidra\`, \`readelf\`, \`strings\`

**Not for:** Anything handled by sibling skills or live sample execution.

## Workflow

1. Confirm the file path, target arch, and what question we are answering first.
2. Pull the static headers, offsets, or raw strings from the artifact.
3. Verify any guesses directly against disassembly or hex bytes.
4. Write up only confirmed findings with exact addresses and tags for inferred items.

## Output Format

\`\`\`markdown
# ${TITLE}: <target>

## File Info
- **SHA-256:** \`<hash>\`
- **Target:** <arch / format>

## Findings
| Offset | Item | Note | Status |
| --- | --- | --- | --- |
| \`0x0000\` | \`<symbol>\` | <what it does> | Verified |
\`\`\`

## Common Pitfalls

- Do not guess arch or endianness from file names; check the header bytes.
- Do not pass off renamed functions as original debug symbols.
- Do not run untrusted binaries on the host machine.
EOF

echo "Created skills/$SLUG/SKILL.md"
