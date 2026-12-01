use std::fmt;
use std::io;
use std::path::PathBuf;

/// Structured error type for `humancut` operations.
#[derive(Debug)]
pub enum HumancutError {
    Io {
        path: PathBuf,
        source: io::Error,
    },
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    Regex {
        pattern_id: String,
        source: regex::Error,
    },
    Validation(Vec<String>),
    NotFound(String),
}

impl fmt::Display for HumancutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Json { path, source } => {
                write!(f, "invalid JSON in {}: {source}", path.display())
            }
            Self::Regex { pattern_id, source } => {
                write!(f, "invalid regex in pattern {pattern_id}: {source}")
            }
            Self::Validation(errors) => {
                writeln!(f, "validation failed ({} issue(s)):", errors.len())?;
                for err in errors {
                    writeln!(f, "  - {err}")?;
                }
                Ok(())
            }
            Self::NotFound(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for HumancutError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json { source, .. } => Some(source),
            Self::Regex { source, .. } => Some(source),
            Self::Validation(_) | Self::NotFound(_) => None,
        }
    }
}

/// Convenience result alias for `humancut`.
pub type Result<T> = std::result::Result<T, HumancutError>;
