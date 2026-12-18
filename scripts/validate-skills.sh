#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SKILLS_DIR="$ROOT_DIR/skills"

if [[ ! -d "$SKILLS_DIR" ]]; then
  echo "Error: skills/ directory not found." >&2
  exit 1
fi

total=0
failures=0

for dir in "$SKILLS_DIR"/*/; do
  [[ -d "$dir" ]] || continue
  total=$((total + 1))
  slug="$(basename "$dir")"
  skill_file="$dir/SKILL.md"
  problems=()

  if [[ ! "$slug" =~ ^[a-z0-9]+(-[a-z0-9]+)*$ ]]; then
    problems+=("Folder name must be kebab-case.")
  fi

  if [[ ! -f "$skill_file" ]]; then
    problems+=("Missing SKILL.md.")
  else
    first_line="$(head -n 1 "$skill_file" || true)"
    if [[ "$first_line" != "---" ]]; then
      problems+=("Missing YAML frontmatter.")
    fi

    fm_name="$(awk '/^name:/{sub(/^name:[[:space:]]*/, ""); print; exit}' "$skill_file" | tr -d '"' | tr -d "'")"
    if [[ "$fm_name" != "$slug" ]]; then
      problems+=("Frontmatter name ($fm_name) must match folder ($slug).")
    fi

    fm_desc="$(awk '/^description:/{sub(/^description:[[:space:]]*/, ""); print; exit}' "$skill_file" | sed 's/^"//; s/"$//')"
    if [[ -z "$fm_desc" ]]; then
      problems+=("Missing description in frontmatter.")
    else
      word_count="$(wc -w <<< "$fm_desc" | tr -d ' ')"
      if (( word_count > 40 )); then
        problems+=("Description exceeds 40 words ($word_count).")
      fi
      desc_lower="$(printf '%s' "$fm_desc" | tr '[:upper:]' '[:lower:]')"
      if [[ "$desc_lower" != use\ when* ]]; then
        problems+=("Description must start with 'Use when...'.")
      fi
    fi

    for section in "## Overview" "## Workflow" "## Output Format" "## Common Pitfalls"; do
      if ! grep -q "^${section}$" "$skill_file"; then
        problems+=("Missing section: ${section}.")
      fi
    done

    if ! grep -q '\*\*Not for:\*\*' "$skill_file"; then
      problems+=("Missing **Not for:** boundary.")
    fi
  fi

  if (( ${#problems[@]} > 0 )); then
    failures=$((failures + 1))
    printf '[FAIL] %s: %s\n' "$slug" "${problems[*]}" >&2
  else
    printf '[PASS] %s\n' "$slug"
  fi
done

printf '\nValidated %d skill(s) with %d failure(s).\n' "$total" "$failures"
(( failures == 0 ))
