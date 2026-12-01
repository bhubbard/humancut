use serde::{Deserialize, Serialize};

/// Root structure for `data/patterns.json`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PatternCatalog {
    pub name: String,
    pub version: String,
    pub categories: Vec<PatternCategory>,
}

impl PatternCatalog {
    /// Returns an iterator over every pattern across all categories.
    pub fn all_patterns(&self) -> impl Iterator<Item = (&PatternCategory, &Pattern)> {
        self.categories
            .iter()
            .flat_map(|cat| cat.patterns.iter().map(move |pat| (cat, pat)))
    }

    /// Total number of patterns in the catalog.
    pub fn total_count(&self) -> usize {
        self.categories.iter().map(|c| c.patterns.len()).sum()
    }

    /// Finds a single pattern by exact ID (case-insensitive).
    pub fn find_by_id(&self, id: &str) -> Option<(&PatternCategory, &Pattern)> {
        self.all_patterns()
            .find(|(_, p)| p.id.eq_ignore_ascii_case(id))
    }
}

/// A top-level pattern category.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PatternCategory {
    pub id: String,
    pub prefix: String,
    pub name: String,
    pub intro: String,
    pub patterns: Vec<Pattern>,
}

/// Signal strength of a pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Strength {
    Weak,
    Medium,
    Strong,
}

impl Strength {
    /// Human-readable lowercase label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Weak => "weak",
            Self::Medium => "medium",
            Self::Strong => "strong",
        }
    }
}

/// Scope where a pattern applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    Prose,
    Social,
    Reply,
    Artifact,
    Regulated,
}

impl Scope {
    /// Lowercase label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Prose => "prose",
            Self::Social => "social",
            Self::Reply => "reply",
            Self::Artifact => "artifact",
            Self::Regulated => "regulated",
        }
    }
}

/// A single anti-slop / humanizer pattern.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Pattern {
    pub id: String,
    pub name: String,
    pub strength: Strength,
    pub scopes: Vec<Scope>,
    pub description: String,
    pub bad: String,
    pub better: String,
    #[serde(default)]
    pub exceptions: Vec<String>,
    #[serde(default)]
    pub sources: Vec<String>,
    #[serde(default)]
    pub lint: Option<LintSpec>,
}

/// Optional deterministic lint specification attached to a pattern.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LintSpec {
    pub mode: LintMode,
    #[serde(default)]
    pub phrases: Vec<String>,
    #[serde(default)]
    pub regexes: Vec<String>,
    #[serde(default)]
    pub min_per_paragraph: Option<usize>,
    #[serde(default)]
    pub builtin: Option<String>,
}

/// Matching mode for deterministic linting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LintMode {
    AnyPhrase,
    AnyRegex,
    ClusterPhrases,
    Builtin,
}

/// Root structure for `data/artifact-rules.json`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ArtifactRules {
    pub name: String,
    pub version: String,
    pub job_forms: Vec<JobForm>,
    pub budgets: ArtifactBudgets,
    pub style_kit: StyleKitSpec,
    pub web_stack: Vec<String>,
    pub security: SecuritySpec,
    pub regulated_bilingual: Vec<String>,
}

/// Mapping from reader job to artifact form and layout.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JobForm {
    pub job: String,
    pub form: String,
    pub layout: String,
}

/// Numeric layout and word budgets for HTML artifacts.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ArtifactBudgets {
    pub header_max_words: usize,
    pub first_screen_min_words: usize,
    pub first_screen_max_words: usize,
    pub max_sections: usize,
    pub max_items_per_card: usize,
    pub max_tables: usize,
    pub max_grid_columns: usize,
    pub max_top_numbers: usize,
    pub allowed_font_sizes_px: Vec<f64>,
}

/// Style kit documentation.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StyleKitSpec {
    pub default_theme: String,
    pub brand_override: String,
    pub allowed_sizes_note: String,
}

/// Web version security rules.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SecuritySpec {
    pub soft_gate: String,
    pub confidential: String,
}
