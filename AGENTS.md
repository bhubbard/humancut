# Guide for agents and contributors

This repository is the single source of truth for `humancut` (currently `v1.1.0`).

## Key files

- `data/patterns.json` — canonical pattern catalog (IDs, strength, scopes, examples, deterministic lint matchers).
- `data/artifact-rules.json` — job-to-form blueprints, layout budgets, style kit tokens, web escalation, and regulated/bilingual rules.
- `templates/` — source templates compiled by `humancut build` into `README.md`, `skills/humancut/SKILL.md`, `skills/humancut-audit/SKILL.md`, `skills/humancut-page/SKILL.md`, and `references/patterns.md`.
- `src/` — Pure-Rust CLI (`lint` with recursive directory walk and `--fix`, `score`, `build`, `validate`, `patterns`) with `.humancut.toml` project configuration support.

## Rules for changes

- Never hand-edit generated files (`README.md`, `skills/*/SKILL.md`, `references/patterns.md`). Edit `data/` or `templates/`, then run `cargo run -- build`.
- Keep one consistent semver (`1.1.0`) across `Cargo.toml`, `data/patterns.json`, `data/artifact-rules.json`, `CHANGELOG.md`, `skills/*/SKILL.md` (`metadata.version`), `.claude-plugin/plugin.json`, `.claude-plugin/marketplace.json`, and `.cursor-plugin/plugin.json`.
- Do NOT add a `version` field to `package.json` (`pi` installs from git).
- Do NOT add `"skills"` to `.cursor-plugin/plugin.json`.
- Do NOT add unsupported top-level YAML fields (`version`, `compatibility`, `allowed-tools`) to any `SKILL.md`.
- Keep `skills/humancut/SKILL.md` <= 3,500 words, `skills/humancut-audit/SKILL.md` <= 2,500 words, and `skills/humancut-page/SKILL.md` <= 3,500 words.
- Before committing, run:
  - `cargo fmt --check`
  - `cargo clippy --all-targets -- -D warnings`
  - `cargo test`
  - `cargo run -- validate --check-sync`
