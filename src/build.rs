use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{HumancutError, Result};
use crate::schema::{ArtifactRules, Pattern, PatternCatalog, Scope, Strength};

/// Embedded canonical patterns JSON so `humancut lint` and `humancut patterns`
/// work from any working directory without requiring `data/` in CWD.
pub const EMBEDDED_PATTERNS_JSON: &str = include_str!("../data/patterns.json");

/// Embedded canonical artifact rules JSON.
pub const EMBEDDED_ARTIFACT_RULES_JSON: &str = include_str!("../data/artifact-rules.json");

/// Loads the embedded `PatternCatalog`.
pub fn load_embedded_catalog() -> Result<PatternCatalog> {
    serde_json::from_str(EMBEDDED_PATTERNS_JSON).map_err(|source| HumancutError::Json {
        path: PathBuf::from("data/patterns.json"),
        source,
    })
}

/// Loads `PatternCatalog` from disk at `<root>/data/patterns.json`.
pub fn load_catalog(root: &Path) -> Result<PatternCatalog> {
    let path = root.join("data/patterns.json");
    let raw = fs::read_to_string(&path).map_err(|source| HumancutError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_str(&raw).map_err(|source| HumancutError::Json { path, source })
}

/// Loads `ArtifactRules` from disk at `<root>/data/artifact-rules.json`.
pub fn load_artifact_rules(root: &Path) -> Result<ArtifactRules> {
    let path = root.join("data/artifact-rules.json");
    let raw = fs::read_to_string(&path).map_err(|source| HumancutError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_str(&raw).map_err(|source| HumancutError::Json { path, source })
}

/// A generated file path (relative to repo root) and its rendered contents.
#[derive(Debug, Clone)]
pub struct GeneratedFile {
    pub rel_path: PathBuf,
    pub content: String,
}

/// Renders all generated Markdown files in memory from `data/` and `templates/`.
pub fn render_all(root: &Path) -> Result<Vec<GeneratedFile>> {
    let catalog = load_catalog(root)?;
    let rules = load_artifact_rules(root)?;

    let skill_tmpl = read_template(root, "templates/SKILL.md.tmpl")?;
    let audit_tmpl = read_template(root, "templates/humancut-audit.SKILL.md.tmpl")?;
    let page_tmpl = read_template(root, "templates/humancut-page.SKILL.md.tmpl")?;
    let readme_tmpl = read_template(root, "templates/README.md.tmpl")?;

    let pattern_count = catalog.total_count().to_string();

    let core_weak_ids = [
        "RY-03", "RY-04", "RY-05", "RY-06", "VO-01", "VO-02", "FM-02", "CH-06",
    ];
    let core_patterns = render_compact_patterns(&catalog, |pat| {
        (pat.scopes
            .iter()
            .any(|s| matches!(s, Scope::Prose | Scope::Reply))
            && matches!(pat.strength, Strength::Strong | Strength::Medium))
            || core_weak_ids.contains(&pat.id.as_str())
    });

    let audit_patterns = render_compact_patterns(&catalog, |pat| {
        pat.id.starts_with("SO-")
            || pat.id.starts_with("IM-")
            || pat.id.starts_with("IN-")
            || matches!(pat.id.as_str(), "UI-15" | "UI-16")
    });

    let artifact_patterns = render_compact_patterns(&catalog, |pat| pat.id.starts_with("UI-"));

    let job_forms_table = render_job_forms_table(&rules);
    let regulated_rules = rules
        .regulated_bilingual
        .iter()
        .map(|r| format!("- {r}"))
        .collect::<Vec<_>>()
        .join("\n");
    let category_table = catalog
        .categories
        .iter()
        .map(|c| format!("| `{}` | {} | {} |", c.prefix, c.name, c.patterns.len()))
        .collect::<Vec<_>>()
        .join("\n");

    let skill_md = skill_tmpl
        .replace("{{VERSION}}", &catalog.version)
        .replace("{{PATTERN_COUNT}}", &pattern_count)
        .replace("{{CORE_PATTERNS}}", &core_patterns);

    let audit_md = audit_tmpl
        .replace("{{VERSION}}", &catalog.version)
        .replace("{{PATTERN_COUNT}}", &pattern_count)
        .replace("{{AUDIT_PATTERNS}}", &audit_patterns);

    let page_md = page_tmpl
        .replace("{{VERSION}}", &catalog.version)
        .replace("{{PATTERN_COUNT}}", &pattern_count)
        .replace("{{JOB_FORMS_TABLE}}", &job_forms_table)
        .replace(
            "{{HEADER_MAX_WORDS}}",
            &rules.budgets.header_max_words.to_string(),
        )
        .replace(
            "{{FIRST_SCREEN_MIN_WORDS}}",
            &rules.budgets.first_screen_min_words.to_string(),
        )
        .replace(
            "{{FIRST_SCREEN_MAX_WORDS}}",
            &rules.budgets.first_screen_max_words.to_string(),
        )
        .replace(
            "{{MAX_TOP_NUMBERS}}",
            &rules.budgets.max_top_numbers.to_string(),
        )
        .replace("{{MAX_SECTIONS}}", &rules.budgets.max_sections.to_string())
        .replace(
            "{{MAX_ITEMS_PER_CARD}}",
            &rules.budgets.max_items_per_card.to_string(),
        )
        .replace("{{MAX_TABLES}}", &rules.budgets.max_tables.to_string())
        .replace(
            "{{MAX_GRID_COLUMNS}}",
            &rules.budgets.max_grid_columns.to_string(),
        )
        .replace("{{WEB_STACK}}", &rules.web_stack.join(", "))
        .replace("{{REGULATED_RULES}}", &regulated_rules)
        .replace("{{ARTIFACT_PATTERNS}}", &artifact_patterns);

    let readme_md = readme_tmpl
        .replace("{{VERSION}}", &catalog.version)
        .replace("{{PATTERN_COUNT}}", &pattern_count)
        .replace("{{CATEGORY_TABLE}}", &category_table);

    let reference_md = render_reference_catalog(&catalog);

    Ok(vec![
        GeneratedFile {
            rel_path: PathBuf::from("skills/humancut/SKILL.md"),
            content: ensure_trailing_newline(skill_md),
        },
        GeneratedFile {
            rel_path: PathBuf::from("skills/humancut-audit/SKILL.md"),
            content: ensure_trailing_newline(audit_md),
        },
        GeneratedFile {
            rel_path: PathBuf::from("skills/humancut-page/SKILL.md"),
            content: ensure_trailing_newline(page_md),
        },
        GeneratedFile {
            rel_path: PathBuf::from("references/patterns.md"),
            content: ensure_trailing_newline(reference_md),
        },
        GeneratedFile {
            rel_path: PathBuf::from("README.md"),
            content: ensure_trailing_newline(readme_md),
        },
    ])
}

/// Writes all generated files to disk under `root`.
pub fn run_build(root: &Path) -> Result<Vec<PathBuf>> {
    let files = render_all(root)?;
    let mut written = Vec::with_capacity(files.len());
    for file in files {
        let dest = root.join(&file.rel_path);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|source| HumancutError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        fs::write(&dest, &file.content).map_err(|source| HumancutError::Io {
            path: dest.clone(),
            source,
        })?;
        written.push(file.rel_path);
    }
    Ok(written)
}

fn read_template(root: &Path, rel: &str) -> Result<String> {
    let path = root.join(rel);
    fs::read_to_string(&path).map_err(|source| HumancutError::Io { path, source })
}

fn ensure_trailing_newline(mut s: String) -> String {
    if !s.ends_with('\n') {
        s.push('\n');
    }
    s
}

fn render_job_forms_table(rules: &ArtifactRules) -> String {
    let mut out = String::from("| Reader job | Build | Layout |\n|---|---|---|\n");
    for jf in &rules.job_forms {
        out.push_str(&format!("| {} | {} | {} |\n", jf.job, jf.form, jf.layout));
    }
    out.trim_end().to_string()
}

fn render_compact_patterns<F>(catalog: &PatternCatalog, predicate: F) -> String
where
    F: Fn(&Pattern) -> bool,
{
    let mut sections = Vec::new();
    for cat in &catalog.categories {
        let matching: Vec<&Pattern> = cat.patterns.iter().filter(|p| predicate(p)).collect();
        if matching.is_empty() {
            continue;
        }
        let mut block = format!("### {} (`{}`)\n\n", cat.name, cat.prefix);
        for pat in matching {
            block.push_str(&format!(
                "- **{} {}** ({}): {} Bad: `{}` → Better: `{}`\n",
                pat.id,
                pat.name,
                pat.strength.as_str(),
                pat.description,
                pat.bad.replace('\n', " "),
                pat.better.replace('\n', " ")
            ));
        }
        sections.push(block.trim_end().to_string());
    }
    sections.join("\n\n")
}

fn render_reference_catalog(catalog: &PatternCatalog) -> String {
    let mut out = format!(
        "<!-- Generated by `humancut build`; edit `data/patterns.json` instead. -->\n\n# Humancut pattern catalog ({} patterns)\n\n",
        catalog.total_count()
    );
    for cat in &catalog.categories {
        out.push_str(&format!(
            "## {} (`{}`)\n\n{}\n\n",
            cat.name, cat.prefix, cat.intro
        ));
        for pat in &cat.patterns {
            let scopes = pat
                .scopes
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!(
                "### {} — {}\n\n- **Strength:** `{}` | **Scopes:** {}\n- **Rule:** {}\n- **Bad:** {}\n- **Better:** {}\n",
                pat.id,
                pat.name,
                pat.strength.as_str(),
                scopes,
                pat.description,
                pat.bad,
                pat.better
            ));
            if !pat.exceptions.is_empty() {
                out.push_str(&format!(
                    "- **When not to act:** {}\n",
                    pat.exceptions.join(" ")
                ));
            }
            if !pat.sources.is_empty() {
                out.push_str(&format!("- **Sources:** {}\n", pat.sources.join(", ")));
            }
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn copy_dir_files(src: &Path, dst: &Path) {
        fs::create_dir_all(dst).expect("mkdir dst");
        for entry in fs::read_dir(src).expect("read_dir src") {
            let entry = entry.expect("dir entry");
            let ty = entry.file_type().expect("file_type");
            let dest_path = dst.join(entry.file_name());
            if ty.is_dir() {
                copy_dir_files(&entry.path(), &dest_path);
            } else if ty.is_file() {
                fs::copy(entry.path(), dest_path).expect("copy file");
            }
        }
    }

    #[test]
    fn run_build_emits_all_five_files_cleanly() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp_root =
            std::env::temp_dir().join(format!("humancut_build_{}_{}", std::process::id(), id));
        copy_dir_files(&manifest_dir.join("data"), &temp_root.join("data"));
        copy_dir_files(
            &manifest_dir.join("templates"),
            &temp_root.join("templates"),
        );

        let written = run_build(&temp_root).expect("run_build succeeds");
        assert_eq!(written.len(), 5);
        for rel in [
            "skills/humancut/SKILL.md",
            "skills/humancut-audit/SKILL.md",
            "skills/humancut-page/SKILL.md",
            "references/patterns.md",
            "README.md",
        ] {
            let p = temp_root.join(rel);
            assert!(p.is_file(), "expected {} to be written", p.display());
            assert!(!fs::read_to_string(&p).unwrap().is_empty());
        }

        let _ = fs::remove_dir_all(&temp_root);
    }
}
