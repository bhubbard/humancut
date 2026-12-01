# Contributing to humancut

Thank you for contributing to `humancut`!

## Single source of truth

`data/` and `templates/` are the canonical sources. **Never hand-edit generated files** (`README.md`, `skills/*/SKILL.md`, or `references/patterns.md`). Always edit the source data or templates and regenerate with `cargo run -- build`.

## Adding or editing patterns

1. Open `data/patterns.json` and locate the relevant category (`ST`, `RY`, `IN`, `FM`, `CH`, `VO`, `SO`, `IM`, `SU`, `AR`, `RG`).
2. Add or update the pattern entry with:
   - Unique `id` (following `<PREFIX>-<NN>`)
   - `name`, `strength` (`strong`, `medium`, or `weak`), and `scopes` (`prose`, `social`, `reply`, `artifact`, `regulated`)
   - `description`, `bad`, `better`, and `exceptions`
   - Optional deterministic `lint` matcher (`any_regex`, `word_list`, etc.)
3. Regenerate all docs and skills:
   ```bash
   cargo run -- build
   ```
4. Verify everything is in sync and passes all checks:
   ```bash
   cargo run -- validate --check-sync
   cargo test
   cargo clippy --all-targets -- -D warnings
   ```

## PR checklist

- [ ] Edited `data/` or `templates/` (not generated `README.md`, `skills/*/SKILL.md`, or `references/patterns.md` directly)
- [ ] Ran `cargo run -- build` and committed regenerated outputs
- [ ] `cargo run -- validate --check-sync` passes
- [ ] `cargo fmt --check` passes
- [ ] `cargo clippy --all-targets -- -D warnings` passes
- [ ] `cargo test` passes
