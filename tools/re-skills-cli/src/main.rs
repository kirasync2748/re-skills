use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

fn find_repo_root() -> PathBuf {
    let mut dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    loop {
        if dir.join("skills").is_dir() {
            return dir;
        }
        if !dir.pop() {
            return PathBuf::from(".");
        }
    }
}

fn is_kebab_case(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn normalize_slug(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.trim().chars() {
        let low = ch.to_ascii_lowercase();
        if low.is_ascii_lowercase() || low.is_ascii_digit() {
            out.push(low);
            prev_dash = false;
        } else if (low == ' ' || low == '_' || low == '-') && !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

fn validate_skill_file(slug: &str, path: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    if !is_kebab_case(slug) {
        problems.push("Folder name must be kebab-case.".to_string());
    }
    let Ok(content) = fs::read_to_string(path) else {
        problems.push("Missing SKILL.md.".to_string());
        return problems;
    };

    if !content.starts_with("---\n") {
        problems.push("Missing YAML frontmatter.".to_string());
    }

    let mut fm_name = String::new();
    let mut fm_desc = String::new();
    for line in content.lines().skip(1) {
        if line.trim() == "---" {
            break;
        }
        if let Some(rest) = line.strip_prefix("name:") {
            fm_name = rest.trim().trim_matches('"').trim_matches('\'').to_string();
        } else if let Some(rest) = line.strip_prefix("description:") {
            fm_desc = rest.trim().trim_matches('"').trim_matches('\'').to_string();
        }
    }

    if fm_name != slug {
        problems.push(format!("Frontmatter name ({fm_name}) must match folder ({slug})."));
    }

    if fm_desc.is_empty() {
        problems.push("Missing description in frontmatter.".to_string());
    } else {
        let words = fm_desc.split_whitespace().count();
        if words > 40 {
            problems.push(format!("Description exceeds 40 words ({words})."));
        }
        if !fm_desc.to_ascii_lowercase().starts_with("use when") {
            problems.push("Description must start with 'Use when...'.".to_string());
        }
    }

    for section in ["## Overview", "## Workflow", "## Output Format", "## Common Pitfalls"] {
        if !content.lines().any(|l| l.trim() == section) {
            problems.push(format!("Missing section: {section}."));
        }
    }

    if !content.contains("**Not for:**") {
        problems.push("Missing **Not for:** boundary.".to_string());
    }

    problems
}

fn cmd_validate(root: &Path) -> i32 {
    let skills_dir = root.join("skills");
    let Ok(entries) = fs::read_dir(&skills_dir) else {
        eprintln!("Error: skills/ directory not found under {}", root.display());
        return 1;
    };

    let mut slugs: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    slugs.sort();

    let mut failures = 0;
    for slug in &slugs {
        let skill_file = skills_dir.join(slug).join("SKILL.md");
        let problems = validate_skill_file(slug, &skill_file);
        if problems.is_empty() {
            println!("[PASS] {slug}");
        } else {
            failures += 1;
            eprintln!("[FAIL] {slug}: {}", problems.join(" "));
        }
    }

    println!("\nValidated {} skill(s) with {} failure(s).", slugs.len(), failures);
    if failures > 0 { 1 } else { 0 }
}

fn cmd_new(root: &Path, raw_slug: &str, raw_title: Option<&str>) -> i32 {
    let slug = normalize_slug(raw_slug);
    if slug.is_empty() {
        eprintln!("Error: invalid slug.");
        return 1;
    }

    let title = match raw_title {
        Some(t) if !t.trim().is_empty() => t.trim().to_string(),
        _ => slug
            .split('-')
            .map(|part| {
                let mut chars = part.chars();
                match chars.next() {
                    Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    };

    let target_dir = root.join("skills").join(&slug);
    let target_file = target_dir.join("SKILL.md");
    if target_file.exists() {
        eprintln!("Error: skills/{slug}/SKILL.md already exists.");
        return 1;
    }

    if let Err(err) = fs::create_dir_all(&target_dir) {
        eprintln!("Error creating directory: {err}");
        return 1;
    }

    let body = format!(
        r#"---
name: {slug}
description: "Use when the user wants to inspect [target] with [tools] and write up a short static report."
---

# {title}

## Overview

Short note on what this workflow produces and why it matters.

**Tools:** `Ghidra`, `readelf`, `strings`

**Not for:** Anything handled by sibling skills or live sample execution.

## Workflow

1. Confirm the file path, target arch, and what question we are answering first.
2. Pull the static headers, offsets, or raw strings from the artifact.
3. Verify any guesses directly against disassembly or hex bytes.
4. Write up only confirmed findings with exact addresses and tags for inferred items.

## Output Format

```markdown
# {title}: <target>

## File Info
- **SHA-256:** `<hash>`
- **Target:** <arch / format>

## Findings
| Offset | Item | Note | Status |
| --- | --- | --- | --- |
| `0x0000` | `<symbol>` | <what it does> | Verified |
```

## Common Pitfalls

- Do not guess arch or endianness from file names; check the header bytes.
- Do not pass off renamed functions as original debug symbols.
- Do not run untrusted binaries on the host machine.
"#
    );

    if let Err(err) = fs::write(&target_file, body) {
        eprintln!("Error writing SKILL.md: {err}");
        return 1;
    }

    println!("Created skills/{slug}/SKILL.md");
    0
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let root = find_repo_root();

    let code = match args.get(1).map(String::as_str) {
        Some("validate") => cmd_validate(&root),
        Some("new") => match args.get(2) {
            Some(slug) => cmd_new(&root, slug, args.get(3).map(String::as_str)),
            None => {
                eprintln!("Usage: re-skills new <slug> [\"Title\"]");
                1
            }
        },
        _ => {
            eprintln!("Usage:\n  re-skills validate\n  re-skills new <slug> [\"Title\"]");
            1
        }
    };

    process::exit(code);
}
