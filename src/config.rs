use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::{HumancutError, Result};

/// Project configuration loaded from `.humancut.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct HumancutConfig {
    /// Override whether em/en dashes are allowed.
    pub allow_dashes: Option<bool>,
    /// Override maximum em/en dashes per paragraph before flagging.
    pub max_em_dashes: Option<usize>,
    /// Case-insensitive pattern IDs to suppress (e.g. `["ST-01", "ry-02"]`).
    pub ignore_patterns: Vec<String>,
    /// Path substrings that auto-select `Profile::Regulated` when profile is `Auto`.
    pub regulated_paths: Vec<String>,
    /// Path substrings that auto-select `Profile::Social` when profile is `Auto`.
    pub social_paths: Vec<String>,
}

/// Loads `.humancut.toml` from an explicit path or by walking ancestors of `start_dir`.
///
/// If `explicit` is `Some`, loads that file directly (returning an error if missing or invalid).
/// Otherwise walks ancestors from `start_dir` looking for `.humancut.toml`, returning
/// `HumancutConfig::default()` if none is found.
pub fn load_config(explicit: Option<&Path>, start_dir: &Path) -> Result<HumancutConfig> {
    if let Some(path) = explicit {
        return parse_config_file(path);
    }

    for dir in start_dir.ancestors() {
        let candidate = dir.join(".humancut.toml");
        if candidate.is_file() {
            return parse_config_file(&candidate);
        }
    }

    Ok(HumancutConfig::default())
}

fn parse_config_file(path: &Path) -> Result<HumancutConfig> {
    let raw = fs::read_to_string(path).map_err(|source| HumancutError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    toml::from_str(&raw).map_err(|err| HumancutError::Config {
        path: path.to_path_buf(),
        message: err.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(name: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("humancut_cfg_{name}_{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn loads_explicit_and_walks_ancestors() {
        let root = make_temp_dir("ancestors");
        let nested = root.join("a/b");
        fs::create_dir_all(&nested).expect("create nested");
        let cfg_path = root.join(".humancut.toml");
        fs::write(
            &cfg_path,
            "allow_dashes = true\nmax_em_dashes = 4\nignore_patterns = [\"ST-01\"]\nregulated_paths = [\"legal/\"]\nsocial_paths = [\"social/\"]\n",
        )
        .expect("write config");

        let found = load_config(None, &nested).expect("load ancestor config");
        assert_eq!(found.allow_dashes, Some(true));
        assert_eq!(found.max_em_dashes, Some(4));
        assert_eq!(found.ignore_patterns, vec!["ST-01"]);
        assert_eq!(found.regulated_paths, vec!["legal/"]);
        assert_eq!(found.social_paths, vec!["social/"]);

        let explicit = load_config(Some(&cfg_path), &nested).expect("load explicit");
        assert_eq!(explicit, found);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_explicit_returns_error() {
        let missing = std::env::temp_dir().join("nonexistent_humancut_cfg_12345.toml");
        assert!(load_config(Some(&missing), Path::new(".")).is_err());
    }

    #[test]
    fn invalid_toml_returns_config_error_and_absent_returns_default() {
        let root = make_temp_dir("invalid_toml");
        let empty_sub = root.join("empty");
        fs::create_dir_all(&empty_sub).expect("mkdir");
        let default_cfg = load_config(None, &empty_sub).expect("default when absent");
        assert_eq!(default_cfg, HumancutConfig::default());

        let bad_cfg = root.join(".humancut.toml");
        fs::write(&bad_cfg, "allow_dashes = [not valid toml").expect("write bad toml");
        let err = load_config(Some(&bad_cfg), &root).unwrap_err();
        assert!(matches!(err, HumancutError::Config { .. }));

        let _ = fs::remove_dir_all(&root);
    }
}
