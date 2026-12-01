pub mod html;
pub mod prose;
pub mod regulated;

use std::fs;
use std::io::{self, Read};
use std::path::Path;

use serde::Serialize;

use crate::build::load_embedded_catalog;
use crate::error::{HumancutError, Result};
use crate::fs_walk::expand_input_paths;
use crate::schema::{PatternCatalog, Scope, Strength};

/// Active lint profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Auto,
    Prose,
    Social,
    Reply,
    Artifact,
    Regulated,
}

impl Profile {
    /// Resolves `Auto` from file extension.
    pub fn resolve(self, path: &str) -> Self {
        if self != Self::Auto {
            return self;
        }
        let lower = path.to_ascii_lowercase();
        if lower.ends_with(".html") || lower.ends_with(".htm") {
            Self::Artifact
        } else {
            Self::Prose
        }
    }

    /// Resolves `Auto` using configured path substrings before falling back to extension.
    pub fn resolve_with_paths(
        self,
        path: &str,
        regulated_paths: &[String],
        social_paths: &[String],
    ) -> Self {
        if self != Self::Auto {
            return self;
        }
        if regulated_paths
            .iter()
            .any(|sub| !sub.is_empty() && path.contains(sub.as_str()))
        {
            return Self::Regulated;
        }
        if social_paths
            .iter()
            .any(|sub| !sub.is_empty() && path.contains(sub.as_str()))
        {
            return Self::Social;
        }
        self.resolve(path)
    }

    /// Scopes active for this profile.
    pub fn scopes(self) -> Vec<Scope> {
        match self {
            Self::Auto | Self::Prose => vec![Scope::Prose],
            Self::Social => vec![Scope::Prose, Scope::Social],
            Self::Reply => vec![Scope::Prose, Scope::Reply],
            Self::Artifact => vec![Scope::Artifact, Scope::Prose],
            Self::Regulated => vec![Scope::Artifact, Scope::Regulated, Scope::Prose],
        }
    }
}

/// Output serialization format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
    Sarif,
}

/// Options controlling `humancut lint`.
#[derive(Debug, Clone)]
pub struct LintOptions {
    pub profile: Profile,
    pub format: OutputFormat,
    pub allow_dashes: bool,
    pub max_em_dashes: usize,
    pub fail_on: Strength,
    pub ignore_patterns: Vec<String>,
    pub regulated_paths: Vec<String>,
    pub social_paths: Vec<String>,
}

impl Default for LintOptions {
    fn default() -> Self {
        Self {
            profile: Profile::Auto,
            format: OutputFormat::Text,
            allow_dashes: false,
            max_em_dashes: 2,
            fail_on: Strength::Weak,
            ignore_patterns: Vec::new(),
            regulated_paths: Vec::new(),
            social_paths: Vec::new(),
        }
    }
}

/// A single deterministic lint finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub pattern_id: String,
    pub pattern_name: String,
    pub strength: Strength,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
}

/// Runs `humancut lint` on one or more file/directory paths (or `-` for stdin).
pub fn lint_paths(paths: &[String], opts: &LintOptions) -> Result<Vec<Finding>> {
    let expanded = expand_input_paths(paths)?;
    let catalog = load_embedded_catalog()?;
    let mut all = Vec::new();
    for path in &expanded {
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
        all.extend(lint_content(path, &content, &catalog, opts)?);
    }
    Ok(all)
}

/// Lints an in-memory string for a given filename and options.
pub fn lint_content(
    file: &str,
    content: &str,
    catalog: &PatternCatalog,
    opts: &LintOptions,
) -> Result<Vec<Finding>> {
    let resolved = opts
        .profile
        .resolve_with_paths(file, &opts.regulated_paths, &opts.social_paths);
    let mut findings = match resolved {
        Profile::Artifact | Profile::Regulated => {
            let mut out = html::lint_html(file, content, catalog, opts)?;
            if resolved == Profile::Regulated {
                out.extend(regulated::lint_regulated(file, content));
            }
            out
        }
        Profile::Prose | Profile::Social | Profile::Reply | Profile::Auto => {
            prose::lint_prose(file, content, catalog, resolved, opts)?
        }
    };

    findings.retain(|f| {
        f.strength >= opts.fail_on
            && !opts
                .ignore_patterns
                .iter()
                .any(|ign| ign.eq_ignore_ascii_case(&f.pattern_id))
    });
    findings.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.pattern_id.cmp(&b.pattern_id))
    });
    Ok(findings)
}

/// Formats findings as text, JSON, or SARIF 2.1.0.
pub fn format_findings(findings: &[Finding], format: OutputFormat) -> Result<String> {
    match format {
        OutputFormat::Text => {
            let lines: Vec<String> = findings
                .iter()
                .map(|f| {
                    let fix_part = f
                        .fix
                        .as_deref()
                        .map(|s| format!(" | fix: {s}"))
                        .unwrap_or_default();
                    format!(
                        "{}:{} [{} {}] ({}) {}{}",
                        f.file,
                        f.line,
                        f.pattern_id,
                        f.pattern_name,
                        f.strength.as_str(),
                        f.message,
                        fix_part
                    )
                })
                .collect();
            Ok(lines.join("\n"))
        }
        OutputFormat::Json => {
            serde_json::to_string_pretty(findings).map_err(|source| HumancutError::Json {
                path: Path::new("<output>").to_path_buf(),
                source,
            })
        }
        OutputFormat::Sarif => {
            let results: Vec<serde_json::Value> = findings
                .iter()
                .map(|f| {
                    let level = match f.strength {
                        Strength::Strong => "error",
                        Strength::Medium => "warning",
                        Strength::Weak => "note",
                    };
                    serde_json::json!({
                        "ruleId": f.pattern_id,
                        "level": level,
                        "message": { "text": format!("{}: {}", f.pattern_name, f.message) },
                        "locations": [{
                            "physicalLocation": {
                                "artifactLocation": { "uri": f.file },
                                "region": { "startLine": f.line.max(1) }
                            }
                        }]
                    })
                })
                .collect();
            let sarif = serde_json::json!({
                "$schema": "https://raw.githubusercontent.com/oasis-tcs/sarif-spec/main/sarif-2.1/schema/sarif-schema-2.1.0.json",
                "version": "2.1.0",
                "runs": [{
                    "tool": {
                        "driver": {
                            "name": "humancut",
                            "version": env!("CARGO_PKG_VERSION")
                        }
                    },
                    "results": results
                }]
            });
            serde_json::to_string_pretty(&sarif).map_err(|source| HumancutError::Json {
                path: Path::new("<sarif>").to_path_buf(),
                source,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_findings_supports_text_json_and_sarif() {
        let findings = vec![
            Finding {
                file: "a.md".into(),
                line: 3,
                pattern_id: "ST-01".into(),
                pattern_name: "Not X, but Y".into(),
                strength: Strength::Strong,
                message: "matched".into(),
                fix: Some("State directly.".into()),
            },
            Finding {
                file: "a.md".into(),
                line: 5,
                pattern_id: "RY-03".into(),
                pattern_name: "Em-dash flood".into(),
                strength: Strength::Weak,
                message: "too many dashes".into(),
                fix: None,
            },
        ];

        let text = format_findings(&findings, OutputFormat::Text).unwrap();
        assert!(
            text.contains("a.md:3 [ST-01 Not X, but Y] (strong) matched | fix: State directly.")
        );
        assert!(text.contains("a.md:5 [RY-03 Em-dash flood] (weak) too many dashes"));

        let json = format_findings(&findings, OutputFormat::Json).unwrap();
        let parsed_json: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed_json.as_array().unwrap().len(), 2);

        let sarif = format_findings(&findings, OutputFormat::Sarif).unwrap();
        let parsed_sarif: serde_json::Value = serde_json::from_str(&sarif).unwrap();
        assert_eq!(parsed_sarif["version"], "2.1.0");
        let results = parsed_sarif["runs"][0]["results"].as_array().unwrap();
        assert_eq!(results[0]["level"], "error");
        assert_eq!(results[1]["level"], "note");
    }

    #[test]
    fn fail_on_strong_filters_out_weak_and_medium() {
        let catalog = load_embedded_catalog().unwrap();
        // ST-01 is strong; ST-11 is medium; RY-03 is weak.
        let md = "It's not just a tool; it's a revolution.\n\n\
            Not a prompt. Not a wrapper. A tool.\n\n\
            The policy — announced Monday — affects three teams — and starts Friday.\n";
        let opts = LintOptions {
            profile: Profile::Prose,
            fail_on: Strength::Strong,
            ..LintOptions::default()
        };
        let findings = lint_content("mix.md", md, &catalog, &opts).unwrap();
        assert!(findings.iter().any(|f| f.pattern_id == "ST-01"));
        assert!(!findings.iter().any(|f| f.pattern_id == "ST-11"));
        assert!(!findings.iter().any(|f| f.pattern_id == "RY-03"));
    }

    #[test]
    fn profile_resolve_with_paths_handles_regulated_and_social() {
        let reg = vec!["legal/".to_string()];
        let soc = vec!["social/".to_string()];
        assert_eq!(
            Profile::Auto.resolve_with_paths("legal/notice.html", &reg, &soc),
            Profile::Regulated
        );
        assert_eq!(
            Profile::Auto.resolve_with_paths("social/post.md", &reg, &soc),
            Profile::Social
        );
        assert_eq!(
            Profile::Auto.resolve_with_paths("docs/page.html", &reg, &soc),
            Profile::Artifact
        );
    }
}
