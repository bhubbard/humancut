# Changelog

## 1.1.1

- Fixed CI `Skills discovery` ANSI color escape handling (`NO_COLOR=1` + `sed` strip) and added `Dogfood repo docs` (`score --min-score 100`) step.
- Switched macOS release runners in `.github/workflows/release.yml` from `macos-14` to `macos-latest`.
- Updated `toml` dependency to `1.2` (superseding Dependabot PR #1).
- Cleaned `README.md` and `AGENTS.md` so all repo documentation scores `100/100` under `humancut score`.

## 1.1.0

- **Multi-skill discovery layout:** Moved the core skill from root `SKILL.md` to `skills/humancut/SKILL.md` alongside `skills/humancut-audit/SKILL.md` and `skills/humancut-page/SKILL.md`, and updated `.claude-plugin/plugin.json` and `package.json` for `npx skills add` and `pi` compatibility.
- **Project configuration (`.humancut.toml`):** Added support for `.humancut.toml` to configure default profile, `min_score`, ignored pattern IDs, and excluded paths.
- **Recursive directory walking:** `humancut lint <dir>` and `humancut score <dir>` now recursively walk directories while respecting ignore/exclude rules.
- **Safe mechanical auto-fixing (`--fix`):** Added `humancut lint --fix` for deterministic, low-risk cleanups (chatbot wrappers, double spaces, curly quotes, etc.).
- **Release workflow:** Added automated multi-platform release builds for macOS, Linux, and Windows on GitHub Releases.
- **Hardened CI:** Added strict formatting, `clippy -D warnings`, test, and `--check-sync` validation gates in CI.
- **README & scoring rubric docs:** Added GitHub badges, a Before/After prose example with `humancut score` output, the `0–100` scoring rubric, `cargo install --git` / prebuilt binary instructions, `.humancut.toml` config, and SARIF / pre-commit hook snippets.
- **Community & security docs:** Added `CONTRIBUTING.md` and `SECURITY.md`.
- **Expanded test coverage:** Added unit and integration tests covering `.humancut.toml`, recursive directory walks, `--fix`, and multi-skill manifest validation.
- **Version alignment:** Synchronized `1.1.0` across manifests, `data/patterns.json`, `data/artifact-rules.json`, and generated skills.

## 1.0.0

- Initial release of `humancut`, merging the best of `blader/humanizer`, `FeedHive/ai-slop-detector`, and `bhubbard/grenade`.
- Canonical deduplicated pattern dataset in `data/patterns.json` and artifact/style rules in `data/artifact-rules.json`.
- Pure-Rust CLI (`humancut`) with `lint` (prose, social, reply, HTML artifact, and regulated profiles), `score` (0–100 pattern hygiene + Before/After comparison with recommended changes), `build`, `validate`, and `patterns` subcommands.
- Multi-agent skill suite: root `SKILL.md` (`humancut`), `skills/humancut-audit/SKILL.md` (`humancut-audit`), and `skills/humancut-page/SKILL.md` (`humancut-page`).
- Packaging manifests for Claude Code, Cursor, Codex/OpenAI, and `pi`.
