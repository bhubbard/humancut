use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, Read};
use std::path::Path;

use serde::Serialize;

use crate::build::load_embedded_catalog;
use crate::error::{HumancutError, Result};
use crate::lint::html::extract_visible_text;
use crate::lint::prose::preprocess_prose;
use crate::lint::{lint_content, Finding, LintOptions, Profile};
use crate::schema::{PatternCatalog, Strength};

/// Hygiene grade derived from the 0–100 pattern score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Grade {
    Clean,
    MinorPolish,
    NeedsRewrite,
    HeavySlop,
}

impl Grade {
    /// Human-readable grade label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Clean => "Clean",
            Self::MinorPolish => "Minor polish",
            Self::NeedsRewrite => "Needs rewrite",
            Self::HeavySlop => "Heavy slop",
        }
    }

    /// Maps a 0–100 score to its grade band.
    pub fn from_score(score: u8) -> Self {
        match score {
            90..=100 => Self::Clean,
            75..=89 => Self::MinorPolish,
            50..=74 => Self::NeedsRewrite,
            _ => Self::HeavySlop,
        }
    }
}

/// Output format for `humancut score`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreOutputFormat {
    Text,
    Json,
    Markdown,
}

/// Finding count grouped by 2-letter pattern prefix (`ST`, `RY`, `VO`, etc.).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CategoryCount {
    pub category: String,
    pub count: usize,
}

/// Pattern-hygiene scorecard for a single file or text buffer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScoreReport {
    pub file: String,
    pub profile: String,
    pub score: u8,
    pub grade: Grade,
    pub word_count: usize,
    pub recommended_changes: usize,
    pub strong_count: usize,
    pub medium_count: usize,
    pub weak_count: usize,
    pub by_category: Vec<CategoryCount>,
    pub findings: Vec<Finding>,
}

/// Change in occurrence count for a single pattern ID between before and after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PatternDelta {
    pub pattern_id: String,
    pub pattern_name: String,
    pub before: usize,
    pub after: usize,
}

/// Before-and-after comparison scorecard.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ComparisonReport {
    pub before: ScoreReport,
    pub after: ScoreReport,
    pub score_delta: i16,
    pub changes_delta: isize,
    pub word_delta: isize,
    pub word_delta_pct: f64,
    pub resolved_patterns: Vec<PatternDelta>,
    pub remaining_patterns: Vec<PatternDelta>,
    pub new_patterns: Vec<PatternDelta>,
}

/// Scores an in-memory string using the active lint profile and options.
pub fn score_content(
    file: &str,
    content: &str,
    catalog: &PatternCatalog,
    opts: &LintOptions,
) -> Result<ScoreReport> {
    let resolved = opts
        .profile
        .resolve_with_paths(file, &opts.regulated_paths, &opts.social_paths);
    let findings = lint_content(file, content, catalog, opts)?;

    let word_count = match resolved {
        Profile::Artifact | Profile::Regulated => extract_visible_text(content)
            .split_whitespace()
            .filter(|w| w.chars().any(|c| c.is_alphanumeric()))
            .count(),
        Profile::Prose | Profile::Social | Profile::Reply | Profile::Auto => {
            preprocess_prose(content)
                .join(" ")
                .split_whitespace()
                .filter(|w| w.chars().any(|c| c.is_alphanumeric()))
                .count()
        }
    };

    let mut strong_count = 0usize;
    let mut medium_count = 0usize;
    let mut weak_count = 0usize;
    let mut seen_per_pattern: HashMap<&str, usize> = HashMap::new();
    let mut cat_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut penalty = 0usize;

    for f in &findings {
        match f.strength {
            Strength::Strong => strong_count += 1,
            Strength::Medium => medium_count += 1,
            Strength::Weak => weak_count += 1,
        }
        let seen = seen_per_pattern.entry(f.pattern_id.as_str()).or_insert(0);
        *seen += 1;
        let weight = match (f.strength, *seen <= 3) {
            (Strength::Strong, true) => 12,
            (Strength::Strong, false) => 3,
            (Strength::Medium, true) => 6,
            (Strength::Medium, false) => 2,
            (Strength::Weak, true) => 3,
            (Strength::Weak, false) => 1,
        };
        penalty += weight;

        let prefix = f
            .pattern_id
            .split('-')
            .next()
            .unwrap_or("OTHER")
            .to_string();
        *cat_counts.entry(prefix).or_insert(0) += 1;
    }

    let score = 100u8.saturating_sub(penalty.min(100) as u8);
    let grade = Grade::from_score(score);

    let mut by_category: Vec<CategoryCount> = cat_counts
        .into_iter()
        .map(|(category, count)| CategoryCount { category, count })
        .collect();
    by_category.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.category.cmp(&b.category))
    });

    Ok(ScoreReport {
        file: file.to_string(),
        profile: profile_label(resolved).to_string(),
        score,
        grade,
        word_count,
        recommended_changes: findings.len(),
        strong_count,
        medium_count,
        weak_count,
        by_category,
        findings,
    })
}

/// Scores a file path (or `-` for stdin).
pub fn score_path(path: &str, opts: &LintOptions) -> Result<ScoreReport> {
    let catalog = load_embedded_catalog()?;
    let content = if path == "-" {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .map_err(|source| HumancutError::Io {
                path: Path::new("<stdin>").to_path_buf(),
                source,
            })?;
        buf
    } else {
        fs::read_to_string(path).map_err(|source| HumancutError::Io {
            path: Path::new(path).to_path_buf(),
            source,
        })?
    };
    score_content(path, &content, &catalog, opts)
}

/// Computes a before-and-after comparison between two `ScoreReport`s.
pub fn compare_reports(before: ScoreReport, after: ScoreReport) -> ComparisonReport {
    let score_delta = after.score as i16 - before.score as i16;
    let changes_delta = after.recommended_changes as isize - before.recommended_changes as isize;
    let word_delta = after.word_count as isize - before.word_count as isize;
    let word_delta_pct = if before.word_count == 0 {
        0.0
    } else {
        let raw = (word_delta as f64 / before.word_count as f64) * 100.0;
        (raw * 10.0).round() / 10.0
    };

    let mut counts: BTreeMap<String, (String, usize, usize)> = BTreeMap::new();
    for f in &before.findings {
        let entry = counts
            .entry(f.pattern_id.clone())
            .or_insert_with(|| (f.pattern_name.clone(), 0, 0));
        entry.1 += 1;
    }
    for f in &after.findings {
        let entry = counts
            .entry(f.pattern_id.clone())
            .or_insert_with(|| (f.pattern_name.clone(), 0, 0));
        entry.2 += 1;
    }

    let mut resolved_patterns = Vec::new();
    let mut remaining_patterns = Vec::new();
    let mut new_patterns = Vec::new();

    for (pattern_id, (pattern_name, b_cnt, a_cnt)) in counts {
        let delta = PatternDelta {
            pattern_id,
            pattern_name,
            before: b_cnt,
            after: a_cnt,
        };
        if a_cnt > b_cnt {
            new_patterns.push(delta);
        } else if a_cnt < b_cnt {
            if a_cnt > 0 {
                remaining_patterns.push(delta.clone());
            }
            resolved_patterns.push(delta);
        } else if a_cnt > 0 {
            remaining_patterns.push(delta);
        }
    }

    ComparisonReport {
        before,
        after,
        score_delta,
        changes_delta,
        word_delta,
        word_delta_pct,
        resolved_patterns,
        remaining_patterns,
        new_patterns,
    }
}

/// Formats a single `ScoreReport`.
pub fn format_score(report: &ScoreReport, format: ScoreOutputFormat) -> Result<String> {
    match format {
        ScoreOutputFormat::Json => {
            serde_json::to_string_pretty(report).map_err(|source| HumancutError::Json {
                path: Path::new("<score>").to_path_buf(),
                source,
            })
        }
        ScoreOutputFormat::Text => {
            let mut out = format!(
                "File:    {} ({})\nScore:   {}/100 — {}\nWords:   {}\nChanges: {} recommended ({} strong, {} medium, {} weak)\n",
                report.file,
                report.profile,
                report.score,
                report.grade.as_str(),
                report.word_count,
                report.recommended_changes,
                report.strong_count,
                report.medium_count,
                report.weak_count
            );
            if !report.by_category.is_empty() {
                let cats = report
                    .by_category
                    .iter()
                    .map(|c| format!("{}={}", c.category, c.count))
                    .collect::<Vec<_>>()
                    .join(", ");
                out.push_str(&format!("Areas:   {cats}\n"));
            }
            if !report.findings.is_empty() {
                out.push_str("\nRecommended changes:\n");
                for (idx, f) in report.findings.iter().enumerate() {
                    let fix = f
                        .fix
                        .as_deref()
                        .map(|s| format!(" -> {s}"))
                        .unwrap_or_default();
                    out.push_str(&format!(
                        "  {}. L{}: [{} {}] ({}) {}{}\n",
                        idx + 1,
                        f.line,
                        f.pattern_id,
                        f.pattern_name,
                        f.strength.as_str(),
                        f.message,
                        fix
                    ));
                }
            }
            Ok(out.trim_end().to_string())
        }
        ScoreOutputFormat::Markdown => {
            let mut out = format!(
                "### Humancut Score: {}/100 ({})\n\n- **File:** `{}` (`{}`)\n- **Words:** {}\n- **Recommended changes:** {} ({} strong, {} medium, {} weak)\n",
                report.score,
                report.grade.as_str(),
                report.file,
                report.profile,
                report.word_count,
                report.recommended_changes,
                report.strong_count,
                report.medium_count,
                report.weak_count
            );
            if !report.findings.is_empty() {
                out.push_str(
                    "\n| Line | ID | Strength | Issue | Recommended fix |\n|---|---|---|---|---|\n",
                );
                for f in &report.findings {
                    out.push_str(&format!(
                        "| {} | `{}` | {} | {} | {} |\n",
                        f.line,
                        f.pattern_id,
                        f.strength.as_str(),
                        escape_md(&f.message),
                        escape_md(f.fix.as_deref().unwrap_or(""))
                    ));
                }
            }
            Ok(out.trim_end().to_string())
        }
    }
}

/// Formats a `ComparisonReport` (before vs after).
pub fn format_comparison(cmp: &ComparisonReport, format: ScoreOutputFormat) -> Result<String> {
    match format {
        ScoreOutputFormat::Json => {
            serde_json::to_string_pretty(cmp).map_err(|source| HumancutError::Json {
                path: Path::new("<score-compare>").to_path_buf(),
                source,
            })
        }
        ScoreOutputFormat::Text => {
            let mut out = format!(
                "Before: {} ({}/100 — {})\nAfter:  {} ({}/100 — {})\n\n",
                cmp.before.file,
                cmp.before.score,
                cmp.before.grade.as_str(),
                cmp.after.file,
                cmp.after.score,
                cmp.after.grade.as_str()
            );
            out.push_str(&format!(
                "Score:               {} -> {} ({})\n",
                cmp.before.score,
                cmp.after.score,
                signed_i16(cmp.score_delta)
            ));
            out.push_str(&format!(
                "Recommended changes: {} -> {} ({})\n",
                cmp.before.recommended_changes,
                cmp.after.recommended_changes,
                signed_isize(cmp.changes_delta)
            ));
            out.push_str(&format!(
                "  Strong / Med / Wk: {}/{}/{} -> {}/{}/{}\n",
                cmp.before.strong_count,
                cmp.before.medium_count,
                cmp.before.weak_count,
                cmp.after.strong_count,
                cmp.after.medium_count,
                cmp.after.weak_count
            ));
            out.push_str(&format!(
                "Words:               {} -> {} ({}, {:+.1}%)\n",
                cmp.before.word_count,
                cmp.after.word_count,
                signed_isize(cmp.word_delta),
                cmp.word_delta_pct
            ));

            if !cmp.resolved_patterns.is_empty() {
                out.push_str("\nResolved patterns:\n");
                for p in &cmp.resolved_patterns {
                    out.push_str(&format!(
                        "  - {} {} ({} -> {})\n",
                        p.pattern_id, p.pattern_name, p.before, p.after
                    ));
                }
            }
            if !cmp.new_patterns.is_empty() {
                out.push_str("\nNew / increased patterns:\n");
                for p in &cmp.new_patterns {
                    out.push_str(&format!(
                        "  - {} {} ({} -> {})\n",
                        p.pattern_id, p.pattern_name, p.before, p.after
                    ));
                }
            }
            if !cmp.after.findings.is_empty() {
                out.push_str("\nRemaining recommended changes:\n");
                for (idx, f) in cmp.after.findings.iter().enumerate() {
                    out.push_str(&format!(
                        "  {}. L{}: [{} {}] {}\n",
                        idx + 1,
                        f.line,
                        f.pattern_id,
                        f.pattern_name,
                        f.message
                    ));
                }
            }
            Ok(out.trim_end().to_string())
        }
        ScoreOutputFormat::Markdown => {
            let mut out = format!(
                "### Humancut Before vs After\n\n| Metric | Before (`{}`) | After (`{}`) | Change |\n|---|---|---|---|\n",
                cmp.before.file, cmp.after.file
            );
            out.push_str(&format!(
                "| Score | {}/100 ({}) | {}/100 ({}) | {} |\n",
                cmp.before.score,
                cmp.before.grade.as_str(),
                cmp.after.score,
                cmp.after.grade.as_str(),
                signed_i16(cmp.score_delta)
            ));
            out.push_str(&format!(
                "| Recommended changes | {} | {} | {} |\n",
                cmp.before.recommended_changes,
                cmp.after.recommended_changes,
                signed_isize(cmp.changes_delta)
            ));
            out.push_str(&format!(
                "| Strong / Medium / Weak | {} / {} / {} | {} / {} / {} | — |\n",
                cmp.before.strong_count,
                cmp.before.medium_count,
                cmp.before.weak_count,
                cmp.after.strong_count,
                cmp.after.medium_count,
                cmp.after.weak_count
            ));
            out.push_str(&format!(
                "| Words | {} | {} | {} ({:+.1}%) |\n",
                cmp.before.word_count,
                cmp.after.word_count,
                signed_isize(cmp.word_delta),
                cmp.word_delta_pct
            ));

            if !cmp.resolved_patterns.is_empty() {
                out.push_str("\n**Resolved:** ");
                let list = cmp
                    .resolved_patterns
                    .iter()
                    .map(|p| format!("`{}` ({} → {})", p.pattern_id, p.before, p.after))
                    .collect::<Vec<_>>()
                    .join(", ");
                out.push_str(&list);
                out.push('\n');
            }
            if !cmp.new_patterns.is_empty() {
                out.push_str("\n**New / regressions:** ");
                let list = cmp
                    .new_patterns
                    .iter()
                    .map(|p| format!("`{}` ({} → {})", p.pattern_id, p.before, p.after))
                    .collect::<Vec<_>>()
                    .join(", ");
                out.push_str(&list);
                out.push('\n');
            }
            if !cmp.remaining_patterns.is_empty() {
                out.push_str("\n**Remaining:** ");
                let list = cmp
                    .remaining_patterns
                    .iter()
                    .map(|p| format!("`{}` ({})", p.pattern_id, p.after))
                    .collect::<Vec<_>>()
                    .join(", ");
                out.push_str(&list);
                out.push('\n');
            }
            Ok(out.trim_end().to_string())
        }
    }
}

fn profile_label(p: Profile) -> &'static str {
    match p {
        Profile::Auto | Profile::Prose => "prose",
        Profile::Social => "social",
        Profile::Reply => "reply",
        Profile::Artifact => "artifact",
        Profile::Regulated => "regulated",
    }
}

fn signed_i16(n: i16) -> String {
    if n > 0 {
        format!("+{n}")
    } else {
        n.to_string()
    }
}

fn signed_isize(n: isize) -> String {
    if n > 0 {
        format!("+{n}")
    } else {
        n.to_string()
    }
}

fn escape_md(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_text_scores_100() {
        let catalog = load_embedded_catalog().unwrap();
        let report = score_content(
            "clean.md",
            "Two engineers shipped the cache patch in three days.\n",
            &catalog,
            &LintOptions::default(),
        )
        .unwrap();
        assert_eq!(report.score, 100);
        assert_eq!(report.grade, Grade::Clean);
        assert_eq!(report.recommended_changes, 0);
    }

    #[test]
    fn diminishing_weight_applies_after_three_hits() {
        let catalog = load_embedded_catalog().unwrap();
        // 5 lines with the same Strong pattern (ST-01), varied starters to avoid RY-02:
        // 3 * 12 + 2 * 3 = 42 penalty => score 58 (Needs rewrite)
        let text = "\
First, it's not just fast; it's simple.
Second, it's not just fast; it's simple.
Third, it's not just fast; it's simple.
Fourth, it's not just fast; it's simple.
Fifth, it's not just fast; it's simple.
";
        let report = score_content("rep.md", text, &catalog, &LintOptions::default()).unwrap();
        assert_eq!(report.strong_count, 5);
        assert_eq!(report.score, 58);
        assert_eq!(report.grade, Grade::NeedsRewrite);
    }

    #[test]
    fn comparison_tracks_resolved_and_regressions() {
        let catalog = load_embedded_catalog().unwrap();
        let before = score_content(
            "before.md",
            "It's not just a tool; it's a revolution. Let that sink in.\n",
            &catalog,
            &LintOptions::default(),
        )
        .unwrap();
        let after = score_content(
            "after.md",
            "Great question! It cuts build times in half.\n",
            &catalog,
            &LintOptions::default(),
        )
        .unwrap();
        let cmp = compare_reports(before, after);
        assert!(cmp.score_delta > 0);
        assert!(cmp.changes_delta < 0);
        assert!(cmp
            .resolved_patterns
            .iter()
            .any(|p| p.pattern_id == "ST-01"));
        assert!(cmp.new_patterns.iter().any(|p| p.pattern_id == "CH-01"));
    }

    #[test]
    fn format_score_and_comparison_cover_all_formats_and_remaining_patterns() {
        let catalog = load_embedded_catalog().unwrap();
        let before = score_content(
            "before.md",
            "It's not just a tool; it's a revolution.\nThe policy — announced Monday — affects teams — and starts Friday.\n",
            &catalog,
            &LintOptions::default(),
        )
        .unwrap();
        let after = score_content(
            "after.md",
            "Great question! The policy — announced Monday — affects teams — and starts Friday.\n",
            &catalog,
            &LintOptions::default(),
        )
        .unwrap();

        // Single-report formatting: Text, Json, Markdown
        let text = format_score(&before, ScoreOutputFormat::Text).unwrap();
        assert!(text.contains("Score:"));
        assert!(text.contains("Areas:"));
        assert!(text.contains("Recommended changes:"));

        let json = format_score(&before, ScoreOutputFormat::Json).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["file"], "before.md");

        let md = format_score(&before, ScoreOutputFormat::Markdown).unwrap();
        assert!(md.contains("### Humancut Score:"));
        assert!(md.contains("| Line | ID | Strength |"));

        // Comparison with resolved (ST-01), remaining (RY-03), and regression (CH-01)
        let cmp = compare_reports(before, after);
        assert!(cmp
            .remaining_patterns
            .iter()
            .any(|p| p.pattern_id == "RY-03"));
        assert!(cmp.new_patterns.iter().any(|p| p.pattern_id == "CH-01"));

        let cmp_text = format_comparison(&cmp, ScoreOutputFormat::Text).unwrap();
        assert!(cmp_text.contains("Resolved patterns:"));
        assert!(cmp_text.contains("New / increased patterns:"));
        assert!(cmp_text.contains("Remaining recommended changes:"));

        let cmp_json = format_comparison(&cmp, ScoreOutputFormat::Json).unwrap();
        let cmp_parsed: serde_json::Value = serde_json::from_str(&cmp_json).unwrap();
        assert!(cmp_parsed["remaining_patterns"].is_array());

        let cmp_md = format_comparison(&cmp, ScoreOutputFormat::Markdown).unwrap();
        assert!(cmp_md.contains("**Resolved:**"));
        assert!(cmp_md.contains("**New / regressions:**"));
        assert!(cmp_md.contains("**Remaining:**"));
    }
}
