# CLAUDE.md

Working rules for `kirasync2748/re-skills`.

- Keep each skill self-contained in `skills/<slug>/SKILL.md`.
- Keep `agents/*.md` short—just role focus and which skills to load.
- Never make up offsets, symbol names, or hashes. Tag guessed names as `Inferred`.
- Defang URLs and IPs (`hxxp`, `[.]`) in forensics notes.
- Validate changes with `bash scripts/validate-skills.sh` or the Rust CLI (`cargo run --manifest-path tools/re-skills-cli/Cargo.toml -- validate`).
