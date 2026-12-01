use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{HumancutError, Result};

const SKIP_DIRS: &[&str] = &[".git", "target", "node_modules", ".next", "dist", "build"];
const ALLOWED_EXTENSIONS: &[&str] = &["md", "markdown", "txt", "html", "htm"];

/// Expands input CLI paths into a flat list of file paths (keeping `"-"` as-is).
///
/// Directory inputs are walked recursively in deterministic sorted order, skipping
/// `.git`, `target`, `node_modules`, `.next`, `dist`, and `build`, and collecting
/// files with `.md`, `.markdown`, `.txt`, `.html`, or `.htm` extensions.
pub fn expand_input_paths(inputs: &[String]) -> Result<Vec<String>> {
    let mut expanded = Vec::new();
    for input in inputs {
        if input == "-" {
            expanded.push(input.clone());
            continue;
        }
        let path = Path::new(input);
        if path.is_dir() {
            let mut collected = Vec::new();
            collect_dir(path, &mut collected)?;
            collected.sort();
            for file in collected {
                expanded.push(file.to_string_lossy().into_owned());
            }
        } else {
            expanded.push(input.clone());
        }
    }
    Ok(expanded)
}

fn collect_dir(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(dir).map_err(|source| HumancutError::Io {
        path: dir.to_path_buf(),
        source,
    })?;

    let mut children = Vec::new();
    for entry_res in entries {
        let entry = entry_res.map_err(|source| HumancutError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        children.push(entry);
    }
    children.sort_by_key(|e| e.file_name());

    for entry in children {
        let path = entry.path();
        let file_type = entry.file_type().map_err(|source| HumancutError::Io {
            path: path.clone(),
            source,
        })?;

        if file_type.is_dir() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if SKIP_DIRS.iter().any(|skip| *skip == name_str.as_ref()) {
                continue;
            }
            collect_dir(&path, out)?;
        } else if file_type.is_file() && has_supported_extension(&path) {
            out.push(path);
        }
    }
    Ok(())
}

fn has_supported_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            let lower = ext.to_ascii_lowercase();
            ALLOWED_EXTENSIONS.contains(&lower.as_str())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn expands_directory_skipping_ignored_dirs() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("humancut_walk_{nanos}"));
        fs::create_dir_all(root.join("sub")).expect("mkdir sub");
        fs::create_dir_all(root.join(".git/objects")).expect("mkdir .git");
        fs::create_dir_all(root.join("node_modules/pkg")).expect("mkdir node_modules");
        fs::create_dir_all(root.join("target/debug")).expect("mkdir target");

        fs::write(root.join("b.md"), "b").expect("write b.md");
        fs::write(root.join("a.txt"), "a").expect("write a.txt");
        fs::write(root.join("sub/c.html"), "<p>c</p>").expect("write c.html");
        fs::write(root.join("sub/ignored.rs"), "fn main() {}").expect("write ignored.rs");
        fs::write(root.join(".git/objects/skip.md"), "skip").expect("write .git skip.md");
        fs::write(root.join("node_modules/pkg/skip.md"), "skip").expect("write skip.md");
        fs::write(root.join("target/debug/skip.txt"), "skip").expect("write skip.txt");

        let res =
            expand_input_paths(&["-".into(), root.to_string_lossy().into_owned()]).expect("expand");
        assert_eq!(res[0], "-");
        assert_eq!(res.len(), 4);
        assert!(res[1].ends_with("a.txt"));
        assert!(res[2].ends_with("b.md"));
        assert!(res[3].ends_with("c.html"));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn passthrough_single_file_and_dash() {
        let res = expand_input_paths(&["-".into(), "some/missing_or_file.md".into()]).unwrap();
        assert_eq!(res, vec!["-", "some/missing_or_file.md"]);
    }
}
