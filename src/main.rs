use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use humancut::build::run_build;
use humancut::config::load_config;
use humancut::error::HumancutError;
use humancut::fix::fix_paths;
use humancut::fs_walk::expand_input_paths;
use humancut::lint::{format_findings, lint_paths, LintOptions, OutputFormat, Profile};
use humancut::patterns_cmd::{list_patterns, show_pattern};
use humancut::schema::{Scope, Strength};
use humancut::score::{
    compare_reports, format_comparison, format_score, score_path, ScoreOutputFormat,
};
use humancut::validate::run_validate;

#[derive(Parser)]
#[command(
    name = "humancut",
    version,
    about = "Remove AI tells from prose, social posts, and HTML pages"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Lint prose, social posts, HTML artifacts, or regulated pages
    Lint {
        /// Files or directories to lint (or '-' for stdin)
        #[arg(required = true)]
        paths: Vec<String>,
        /// Lint profile
        #[arg(long, value_enum, default_value_t = CliProfile::Auto)]
        profile: CliProfile,
        /// Output format
        #[arg(long, value_enum, default_value_t = CliFormat::Text)]
        format: CliFormat,
        /// Allow em/en dashes (matches writer voice sample)
        #[arg(long)]
        allow_dashes: bool,
        /// Maximum em/en dashes per paragraph before flagging [default: 2]
        #[arg(long)]
        max_em_dashes: Option<usize>,
        /// Minimum strength level to report and fail on
        #[arg(long, value_enum, default_value_t = CliStrength::Weak)]
        fail_on: CliStrength,
        /// Path to .humancut.toml config file
        #[arg(long)]
        config: Option<PathBuf>,
        /// Apply safe mechanical fixes (invisible spaces, ChatGPT tracking params, curly quotes)
        #[arg(long)]
        fix: bool,
    },
    /// Score a draft (0-100 pattern hygiene) or compare Before vs After
    Score {
        /// File to score (or 'before' file when comparing; '-' for stdin)
        before: String,
        /// Optional 'after' file for before/after comparison
        after: Option<String>,
        /// Lint profile
        #[arg(long, value_enum, default_value_t = CliProfile::Auto)]
        profile: CliProfile,
        /// Output format
        #[arg(long, value_enum, default_value_t = CliScoreFormat::Text)]
        format: CliScoreFormat,
        /// Allow em/en dashes (matches writer voice sample)
        #[arg(long)]
        allow_dashes: bool,
        /// Maximum em/en dashes per paragraph before flagging [default: 2]
        #[arg(long)]
        max_em_dashes: Option<usize>,
        /// Exit 1 if score (or 'after' score) is below this threshold
        #[arg(long)]
        min_score: Option<u8>,
        /// Path to .humancut.toml config file
        #[arg(long)]
        config: Option<PathBuf>,
    },
    /// Regenerate README.md, SKILL.md files, and references/patterns.md from data/
    Build {
        /// Repository root directory
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
    /// Validate package manifests, versions, regexes, word budgets, and sync
    Validate {
        /// Repository root directory
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Fail if generated files differ from `humancut build`
        #[arg(long)]
        check_sync: bool,
    },
    /// Browse the canonical pattern catalog
    Patterns {
        #[command(subcommand)]
        action: PatternsAction,
    },
}

#[derive(Subcommand)]
enum PatternsAction {
    /// List patterns with optional filters
    List {
        #[arg(long)]
        category: Option<String>,
        #[arg(long, value_enum)]
        strength: Option<CliStrength>,
        #[arg(long, value_enum)]
        scope: Option<CliScope>,
    },
    /// Show full details for one pattern ID (e.g. ST-01)
    Show { id: String },
}

#[derive(Clone, Copy, ValueEnum)]
enum CliProfile {
    Auto,
    Prose,
    Social,
    Reply,
    Artifact,
    Regulated,
}

impl From<CliProfile> for Profile {
    fn from(p: CliProfile) -> Self {
        match p {
            CliProfile::Auto => Self::Auto,
            CliProfile::Prose => Self::Prose,
            CliProfile::Social => Self::Social,
            CliProfile::Reply => Self::Reply,
            CliProfile::Artifact => Self::Artifact,
            CliProfile::Regulated => Self::Regulated,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum CliFormat {
    Text,
    Json,
    Sarif,
}

#[derive(Clone, Copy, ValueEnum)]
enum CliScoreFormat {
    Text,
    Json,
    Markdown,
}

impl From<CliScoreFormat> for ScoreOutputFormat {
    fn from(f: CliScoreFormat) -> Self {
        match f {
            CliScoreFormat::Text => Self::Text,
            CliScoreFormat::Json => Self::Json,
            CliScoreFormat::Markdown => Self::Markdown,
        }
    }
}

impl From<CliFormat> for OutputFormat {
    fn from(f: CliFormat) -> Self {
        match f {
            CliFormat::Text => Self::Text,
            CliFormat::Json => Self::Json,
            CliFormat::Sarif => Self::Sarif,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum CliStrength {
    Weak,
    Medium,
    Strong,
}

impl From<CliStrength> for Strength {
    fn from(s: CliStrength) -> Self {
        match s {
            CliStrength::Weak => Self::Weak,
            CliStrength::Medium => Self::Medium,
            CliStrength::Strong => Self::Strong,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum CliScope {
    Prose,
    Social,
    Reply,
    Artifact,
    Regulated,
}

impl From<CliScope> for Scope {
    fn from(s: CliScope) -> Self {
        match s {
            CliScope::Prose => Self::Prose,
            CliScope::Social => Self::Social,
            CliScope::Reply => Self::Reply,
            CliScope::Artifact => Self::Artifact,
            CliScope::Regulated => Self::Regulated,
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> humancut::error::Result<ExitCode> {
    match cli.command {
        Commands::Lint {
            paths,
            profile,
            format,
            allow_dashes,
            max_em_dashes,
            fail_on,
            config,
            fix,
        } => {
            let cwd = std::env::current_dir().map_err(|source| HumancutError::Io {
                path: PathBuf::from("."),
                source,
            })?;
            let cfg = load_config(config.as_deref(), &cwd)?;
            let opts = LintOptions {
                profile: profile.into(),
                format: format.into(),
                allow_dashes: allow_dashes || cfg.allow_dashes.unwrap_or(false),
                max_em_dashes: max_em_dashes.or(cfg.max_em_dashes).unwrap_or(2),
                fail_on: fail_on.into(),
                ignore_patterns: cfg.ignore_patterns,
                regulated_paths: cfg.regulated_paths,
                social_paths: cfg.social_paths,
            };
            let target_paths = if fix {
                let expanded = expand_input_paths(&paths)?;
                let report = fix_paths(&expanded)?;
                eprintln!(
                    "Fixed {} file(s): {} invisible char(s), {} tracking param(s), {} curly quote(s)",
                    report.files_changed,
                    report.invisible_chars_fixed,
                    report.tracking_params_fixed,
                    report.curly_quotes_fixed
                );
                expanded
            } else {
                paths
            };
            let findings = lint_paths(&target_paths, &opts)?;
            let rendered = format_findings(&findings, opts.format)?;
            if !rendered.is_empty() {
                println!("{rendered}");
            }
            if findings.is_empty() {
                Ok(ExitCode::SUCCESS)
            } else {
                Ok(ExitCode::FAILURE)
            }
        }
        Commands::Score {
            before,
            after,
            profile,
            format,
            allow_dashes,
            max_em_dashes,
            min_score,
            config,
        } => {
            let cwd = std::env::current_dir().map_err(|source| HumancutError::Io {
                path: PathBuf::from("."),
                source,
            })?;
            let cfg = load_config(config.as_deref(), &cwd)?;
            let opts = LintOptions {
                profile: profile.into(),
                allow_dashes: allow_dashes || cfg.allow_dashes.unwrap_or(false),
                max_em_dashes: max_em_dashes.or(cfg.max_em_dashes).unwrap_or(2),
                ignore_patterns: cfg.ignore_patterns,
                regulated_paths: cfg.regulated_paths,
                social_paths: cfg.social_paths,
                ..LintOptions::default()
            };
            let fmt: ScoreOutputFormat = format.into();
            let before_report = score_path(&before, &opts)?;
            let target_score = if let Some(after_path) = after {
                let after_report = score_path(&after_path, &opts)?;
                let score = after_report.score;
                let cmp = compare_reports(before_report, after_report);
                println!("{}", format_comparison(&cmp, fmt)?);
                score
            } else {
                let score = before_report.score;
                println!("{}", format_score(&before_report, fmt)?);
                score
            };
            if let Some(min) = min_score {
                if target_score < min {
                    return Ok(ExitCode::FAILURE);
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Build { root } => {
            let files = run_build(&root)?;
            println!("Built {} files:", files.len());
            for f in files {
                println!("  {}", f.display());
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Validate { root, check_sync } => {
            let summary = run_validate(&root, check_sync)?;
            println!(
                "humancut v{} valid ({} patterns; words: root={}, audit={}, page={})",
                summary.version,
                summary.pattern_count,
                summary.root_skill_words,
                summary.audit_skill_words,
                summary.page_skill_words
            );
            Ok(ExitCode::SUCCESS)
        }
        Commands::Patterns { action } => {
            match action {
                PatternsAction::List {
                    category,
                    strength,
                    scope,
                } => {
                    let out = list_patterns(
                        category.as_deref(),
                        strength.map(Into::into),
                        scope.map(Into::into),
                    )?;
                    if !out.is_empty() {
                        println!("{out}");
                    }
                }
                PatternsAction::Show { id } => {
                    let out = show_pattern(&id)?;
                    print!("{out}");
                }
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}
