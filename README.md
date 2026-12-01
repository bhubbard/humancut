# humancut

Remove AI writing tells, audit drafts for slop, and build scannable HTML pages.

`humancut` merges the best of three open-source projects into one Pure-Rust CLI and multi-agent skill suite:
- **[blader/humanizer](https://github.com/blader/humanizer)** — editorial craft, severity tiering, voice-sample matching, fact-preservation audit, prompt-injection defense, and multi-agent packaging.
- **[FeedHive/ai-slop-detector](https://github.com/FeedHive/ai-slop-detector)** — structured pattern dataset, non-destructive audit mode, social/LinkedIn slop, and cliché metaphors.
- **[bhubbard/grenade](https://github.com/bhubbard/grenade)** — job-to-form HTML artifact blueprints, strict layout/word budgets, restrained 5-size style kit, regulated/bilingual rules, and Pure-Rust linting.

## Skills

| Skill | File | Purpose |
|---|---|---|
| `humancut` | [`SKILL.md`](SKILL.md) | Rewrite AI-sounding prose into the writer's voice without changing facts |
| `humancut-audit` | [`skills/humancut-audit/SKILL.md`](skills/humancut-audit/SKILL.md) | Non-destructive slop audit (`[ID] Pattern — quote — fix`) across prose, social, reply, and regulated profiles |
| `humancut-page` | [`skills/humancut-page/SKILL.md`](skills/humancut-page/SKILL.md) | Build or rebuild HTML artifacts, web apps, and regulated/bilingual pages with zero visual slop |

## Install

### Claude Code
```text
/plugin marketplace add bhubbard/humancut
/plugin install humancut@humancut
```

### Codex / Cursor / Gemini CLI / Other Agents
```bash
npx skills add bhubbard/humancut --global --agent '*'
```

### pi
```bash
pi install git:github.com/bhubbard/humancut
```

### Pure-Rust CLI
```bash
cargo install --path .
```

## CLI usage

```bash
# Lint prose, social posts, HTML artifacts, or regulated pages
humancut lint draft.md
humancut lint --profile social post.md
humancut lint --profile regulated landing.html
humancut lint --format sarif examples/sloppy-dashboard.html

# Score a draft (0-100 pattern hygiene, NOT "AI probability %") or compare Before vs After
humancut score examples/sloppy-prose.md
humancut score examples/sloppy-prose.md examples/clean-prose.md
humancut score examples/sloppy-dashboard.html examples/fixed-dashboard.html --format markdown
humancut score draft.md --min-score 90

# Browse the 86 patterns
humancut patterns list --strength strong
humancut patterns show ST-01

# Regenerate README.md, SKILL.md files, and references/patterns.md from data/
humancut build

# Validate manifests, version sync, word budgets, and zero template drift
humancut validate --check-sync
```

## Pattern categories (86 total)

| Prefix | Category | Patterns |
|---|---|---|
| `ST` | Staging and contrasts | 12 |
| `RY` | Rhythm and structure | 13 |
| `VO` | Vocabulary and stock phrases | 6 |
| `IN` | Inflation, vagueness, and borrowed authority | 10 |
| `IM` | Imagery and cliché metaphors | 3 |
| `FM` | Formatting and punctuation | 9 |
| `CH` | Chatbot and draft residue | 7 |
| `SO` | Social media and LinkedIn slop | 9 |
| `AU` | Audience and reply mismatch | 1 |
| `UI` | Visual, layout, and regulated artifacts | 16 |

See [`references/patterns.md`](references/patterns.md) for the full catalog.

## Examples

- **HTML artifacts (9 forms & before/after):** [`sloppy-dashboard.html`](examples/sloppy-dashboard.html) → [`fixed-dashboard.html`](examples/fixed-dashboard.html), [`decision-page.html`](examples/decision-page.html), [`monthly-report.html`](examples/monthly-report.html), [`hiring-dashboard.html`](examples/hiring-dashboard.html), [`expense-guide.html`](examples/expense-guide.html), [`pitch-slides.html`](examples/pitch-slides.html), [`deal-pricer.html`](examples/deal-pricer.html), [`support-cheat-sheet.html`](examples/support-cheat-sheet.html)
- **Prose & social:** [`sloppy-prose.md`](examples/sloppy-prose.md) → [`clean-prose.md`](examples/clean-prose.md), [`sloppy-social.md`](examples/sloppy-social.md) → [`clean-social.md`](examples/clean-social.md)
- **Regulated:** [`regulated-sloppy.html`](examples/regulated-sloppy.html) → [`regulated-clean.html`](examples/regulated-clean.html)

## License

MIT. See [`LICENSE`](LICENSE).
