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
    Config {
        path: PathBuf,
        message: String,
    },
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
            Self::Config { path, message } => {
                write!(f, "invalid config {}: {message}", path.display())
            }
        }
    }
}

impl std::error::Error for HumancutError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json { source, .. } => Some(source),
            Self::Regex { source, .. } => Some(source),
            Self::Validation(_) | Self::NotFound(_) | Self::Config { .. } => None,
        }
    }
}

/// Convenience result alias for `humancut`.
pub type Result<T> = std::result::Result<T, HumancutError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn display_and_source_for_all_variants() {
        let io_err = HumancutError::Io {
            path: PathBuf::from("missing.md"),
            source: io::Error::new(io::ErrorKind::NotFound, "no such file"),
        };
        assert!(io_err.to_string().contains("missing.md"));
        assert!(io_err.source().is_some());

        let json_src = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
        let json_err = HumancutError::Json {
            path: PathBuf::from("bad.json"),
            source: json_src,
        };
        assert!(json_err.to_string().contains("invalid JSON in bad.json"));
        assert!(json_err.source().is_some());

        #[allow(clippy::invalid_regex)]
        let regex_src = regex::Regex::new("[unclosed").unwrap_err();
        let regex_err = HumancutError::Regex {
            pattern_id: "ST-99".into(),
            source: regex_src,
        };
        assert!(regex_err
            .to_string()
            .contains("invalid regex in pattern ST-99"));
        assert!(regex_err.source().is_some());

        let cfg_err = HumancutError::Config {
            path: PathBuf::from(".humancut.toml"),
            message: "expected '='".into(),
        };
        assert!(cfg_err
            .to_string()
            .contains("invalid config .humancut.toml: expected '='"));
        assert!(cfg_err.source().is_none());

        let val_err = HumancutError::Validation(vec!["bad version".into(), "drift".into()]);
        let val_msg = val_err.to_string();
        assert!(val_msg.contains("validation failed (2 issue(s))"));
        assert!(val_msg.contains("bad version"));
        assert!(val_msg.contains("drift"));
        assert!(val_err.source().is_none());

        let nf_err = HumancutError::NotFound("pattern ZZ-99 not found".into());
        assert_eq!(nf_err.to_string(), "pattern ZZ-99 not found");
        assert!(nf_err.source().is_none());
    }
}
