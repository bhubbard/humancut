# Changelog

## 1.0.0

- Initial release of `humancut`, merging the best of `blader/humanizer`, `FeedHive/ai-slop-detector`, and `bhubbard/grenade`.
- Canonical deduplicated pattern dataset in `data/patterns.json` and artifact/style rules in `data/artifact-rules.json`.
- Pure-Rust CLI (`humancut`) with `lint` (prose, social, reply, HTML artifact, and regulated profiles), `score` (0–100 pattern hygiene + Before/After comparison with recommended changes), `build`, `validate`, and `patterns` subcommands.
- Multi-agent skill suite: root `SKILL.md` (`humancut`), `skills/humancut-audit/SKILL.md` (`humancut-audit`), and `skills/humancut-page/SKILL.md` (`humancut-page`).
- Packaging manifests for Claude Code, Cursor, Codex/OpenAI, and `pi`.
