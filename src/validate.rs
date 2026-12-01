use std::collections::HashSet;
use std::fs;
use std::path::Path;

use regex::Regex;
use serde_json::Value;

use crate::build::{load_catalog, render_all};
use crate::error::{HumancutError, Result};

/// Summary returned when validation succeeds.
#[derive(Debug, Clone)]
pub struct ValidationSummary {
    pub version: String,
    pub pattern_count: usize,
    pub root_skill_words: usize,
    pub audit_skill_words: usize,
    pub page_skill_words: usize,
}

/// Validates manifests, versions, pattern definitions, regexes, word budgets,
/// and optionally checks that generated files match `humancut build`.
pub fn run_validate(root: &Path, check_sync: bool) -> Result<ValidationSummary> {
    let mut errors = Vec::new();

    let catalog = load_catalog(root)?;
    let expected_version = catalog.version.clone();

    // 1. Check Cargo.toml version
    let cargo_toml = read_str(root, "Cargo.toml", &mut errors);
    if let Some(v) = extract_regex(&cargo_toml, r#"(?m)^version\s*=\s*"([^"]+)""#) {
        if v != expected_version {
            errors.push(format!("Cargo.toml version {v:?} != {expected_version:?}"));
        }
    } else {
        errors.push("Cargo.toml missing package version".into());
    }

    // 2. Check CHANGELOG.md heading
    let changelog = read_str(root, "CHANGELOG.md", &mut errors);
    if let Some(v) = extract_regex(&changelog, r"(?m)^## ([0-9]+\.[0-9]+\.[0-9]+)$") {
        if v != expected_version {
            errors.push(format!(
                "CHANGELOG.md top version {v:?} != {expected_version:?}"
            ));
        }
    } else {
        errors.push("CHANGELOG.md missing semver heading".into());
    }

    // 3. Check skills word budgets, YAML frontmatter, and metadata.version
    let skill_specs = [
        ("SKILL.md", 3500usize),
        ("skills/humancut-audit/SKILL.md", 2500usize),
        ("skills/humancut-page/SKILL.md", 3500usize),
    ];
    let mut word_counts = [0usize; 3];
    let mut root_desc_first_sentence = String::new();

    for (idx, (rel, max_words)) in skill_specs.iter().enumerate() {
        let content = read_str(root, rel, &mut errors);
        let words = content.split_whitespace().count();
        word_counts[idx] = words;
        if words > *max_words {
            errors.push(format!("{rel} has {words} words (max {max_words})"));
        }
        if !content.starts_with("---\n") {
            errors.push(format!(
                "{rel} must start with YAML frontmatter '---' at byte 0"
            ));
        } else if let Some(yaml) = extract_regex(&content, r"(?s)\A---\n(.*?)\n---\n") {
            for forbidden in ["version:", "compatibility:", "allowed-tools:"] {
                if yaml.lines().any(|l| l.starts_with(forbidden)) {
                    errors.push(format!(
                        "{rel} contains unsupported top-level YAML field {forbidden}"
                    ));
                }
            }
            if let Some(v) = extract_regex(&yaml, r#"(?m)^\s+version:\s*"([^"]+)""#) {
                if v != expected_version {
                    errors.push(format!(
                        "{rel} metadata.version {v:?} != {expected_version:?}"
                    ));
                }
            } else {
                errors.push(format!("{rel} missing metadata.version"));
            }
            if idx == 0 {
                if let Some(desc_block) =
                    extract_regex(&yaml, r"(?m)^description:\s*\|\n((?:  .*\n)+)")
                {
                    let joined = desc_block.split_whitespace().collect::<Vec<_>>().join(" ");
                    root_desc_first_sentence = joined
                        .split('.')
                        .next()
                        .map(|s| format!("{s}."))
                        .unwrap_or(joined);
                }
            }
        }
    }

    // 4. Check plugin manifests
    check_json_manifest(
        root,
        ".claude-plugin/plugin.json",
        &expected_version,
        &root_desc_first_sentence,
        &mut errors,
        |val, errs| {
            if val.get("skills").and_then(|v| v.as_array()).is_none() {
                errs.push(".claude-plugin/plugin.json must define 'skills' array".into());
            }
        },
    );

    check_json_manifest(
        root,
        ".cursor-plugin/plugin.json",
        &expected_version,
        &root_desc_first_sentence,
        &mut errors,
        |val, errs| {
            if val.get("name").and_then(|v| v.as_str()) != Some("humancut") {
                errs.push(".cursor-plugin/plugin.json name must be 'humancut'".into());
            }
            if val.get("skills").is_some() {
                errs.push(
                    ".cursor-plugin/plugin.json must omit 'skills' so Cursor loads root SKILL.md"
                        .into(),
                );
            }
        },
    );

    if let Some(mkt) = read_json(root, ".claude-plugin/marketplace.json", &mut errors) {
        if let Some(plugins) = mkt.get("plugins").and_then(|p| p.as_array()) {
            for plugin in plugins {
                if plugin.get("version").and_then(|v| v.as_str()) != Some(expected_version.as_str())
                {
                    errors.push(".claude-plugin/marketplace.json plugin version mismatch".into());
                }
                if !root_desc_first_sentence.is_empty()
                    && plugin.get("description").and_then(|v| v.as_str())
                        != Some(root_desc_first_sentence.as_str())
                {
                    errors.push(".claude-plugin/marketplace.json description does not match root SKILL.md first sentence".into());
                }
            }
        }
    }

    if let Some(pkg) = read_json(root, "package.json", &mut errors) {
        if pkg.get("version").is_some() {
            errors.push(
                "package.json must NOT contain a 'version' field (pi installs from git)".into(),
            );
        }
        if pkg
            .pointer("/pi/skills")
            .and_then(|v| v.as_array())
            .is_none()
        {
            errors.push("package.json must define 'pi.skills'".into());
        }
    }

    // 5. Validate patterns.json integrity & regex compilation
    let mut seen_ids = HashSet::new();
    let id_re = Regex::new(r"^[A-Z]{2}-[0-9]{2}$").map_err(|source| HumancutError::Regex {
        pattern_id: "validator".into(),
        source,
    })?;
    for (_, pat) in catalog.all_patterns() {
        if !id_re.is_match(&pat.id) {
            errors.push(format!("invalid pattern ID format: {}", pat.id));
        }
        if !seen_ids.insert(pat.id.clone()) {
            errors.push(format!("duplicate pattern ID: {}", pat.id));
        }
        if pat.name.trim().is_empty()
            || pat.description.trim().is_empty()
            || pat.bad.trim().is_empty()
            || pat.better.trim().is_empty()
        {
            errors.push(format!("pattern {} has empty required text field", pat.id));
        }
        if pat.scopes.is_empty() {
            errors.push(format!("pattern {} has no scopes", pat.id));
        }
        if let Some(lint) = &pat.lint {
            for raw_re in &lint.regexes {
                if let Err(e) = Regex::new(raw_re) {
                    errors.push(format!("pattern {} invalid regex {raw_re:?}: {e}", pat.id));
                }
            }
        }
    }

    // 5b. Cross-reference check: every pattern ID mentioned in generated SKILL.md files
    // must exist in data/patterns.json, and workflow IDs in root SKILL.md must appear in its own list.
    if let Ok(xref_re) = Regex::new(r"\b([A-Z]{2}-[0-9]{2})\b") {
        for (rel, _) in &skill_specs {
            let content = read_str(root, rel, &mut errors);
            for cap in xref_re.captures_iter(&content) {
                if let Some(id) = cap.get(1).map(|m| m.as_str()) {
                    if !seen_ids.contains(id) {
                        errors.push(format!("{rel} references unknown pattern ID {id}"));
                    }
                }
            }
        }
        let root_skill = read_str(root, "SKILL.md", &mut errors);
        if let Some((workflow, body)) = root_skill.split_once("## Core prose and reply patterns") {
            for cap in xref_re.captures_iter(workflow) {
                if let Some(id) = cap.get(1).map(|m| m.as_str()) {
                    let needle = format!("**{id} ");
                    if !body.contains(&needle) {
                        errors.push(format!(
                            "SKILL.md workflow references {id} which is missing from its Core patterns section"
                        ));
                    }
                }
            }
        }
    }

    // 6. Optional zero-drift sync check against `humancut build`
    if check_sync {
        let expected_files = render_all(root)?;
        for gf in expected_files {
            let disk_path = root.join(&gf.rel_path);
            match fs::read_to_string(&disk_path) {
                Ok(actual) if actual != gf.content => {
                    errors.push(format!(
                        "{} is out of sync with data/ and templates/; run `humancut build`",
                        gf.rel_path.display()
                    ));
                }
                Err(e) => {
                    errors.push(format!(
                        "missing generated file {}: {e}",
                        gf.rel_path.display()
                    ));
                }
                Ok(_) => {}
            }
        }
    }

    if !errors.is_empty() {
        return Err(HumancutError::Validation(errors));
    }

    Ok(ValidationSummary {
        version: expected_version,
        pattern_count: catalog.total_count(),
        root_skill_words: word_counts[0],
        audit_skill_words: word_counts[1],
        page_skill_words: word_counts[2],
    })
}

fn read_str(root: &Path, rel: &str, errors: &mut Vec<String>) -> String {
    let path = root.join(rel);
    match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            errors.push(format!("cannot read {rel}: {e}"));
            String::new()
        }
    }
}

fn read_json(root: &Path, rel: &str, errors: &mut Vec<String>) -> Option<Value> {
    let raw = read_str(root, rel, errors);
    if raw.is_empty() {
        return None;
    }
    match serde_json::from_str(&raw) {
        Ok(v) => Some(v),
        Err(e) => {
            errors.push(format!("invalid JSON in {rel}: {e}"));
            None
        }
    }
}

fn check_json_manifest<F>(
    root: &Path,
    rel: &str,
    expected_version: &str,
    expected_desc: &str,
    errors: &mut Vec<String>,
    extra: F,
) where
    F: FnOnce(&Value, &mut Vec<String>),
{
    if let Some(val) = read_json(root, rel, errors) {
        if val.get("version").and_then(|v| v.as_str()) != Some(expected_version) {
            errors.push(format!("{rel} version != {expected_version:?}"));
        }
        if !expected_desc.is_empty()
            && val.get("description").and_then(|v| v.as_str()) != Some(expected_desc)
        {
            errors.push(format!(
                "{rel} description does not match root SKILL.md first sentence"
            ));
        }
        extra(&val, errors);
    }
}

fn extract_regex(haystack: &str, pattern: &str) -> Option<String> {
    let re = Regex::new(pattern).ok()?;
    let caps = re.captures(haystack)?;
    caps.get(1).map(|m| m.as_str().to_string())
}
