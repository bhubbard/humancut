use std::fs;
use std::path::Path;

use crate::error::{HumancutError, Result};

/// Counts of mechanical fixes applied to a single content buffer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FixStats {
    pub invisible_chars_fixed: usize,
    pub tracking_params_fixed: usize,
    pub curly_quotes_fixed: usize,
}

impl FixStats {
    fn add_assign(&mut self, other: Self) {
        self.invisible_chars_fixed += other.invisible_chars_fixed;
        self.tracking_params_fixed += other.tracking_params_fixed;
        self.curly_quotes_fixed += other.curly_quotes_fixed;
    }
}

/// Summary report returned by `fix_paths`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FixReport {
    pub files_changed: usize,
    pub invisible_chars_fixed: usize,
    pub tracking_params_fixed: usize,
    pub curly_quotes_fixed: usize,
}

/// Applies safe, mechanical fixes to prose outside YAML frontmatter, fenced code
/// blocks, and inline code spans.
///
/// Fixes applied:
/// - `FM-07`: `\u{202F}` -> `" "` and `\u{200B}` -> `""`.
/// - `CH-07`: strips `utm_source=chatgpt.com` query parameters cleanly.
/// - `FM-05`: normalizes curly double quotes (`“`/`”` -> `"`) and curly apostrophes (`’` -> `'`).
pub fn fix_content(content: &str) -> (String, FixStats) {
    let mut out = String::with_capacity(content.len());
    let mut stats = FixStats::default();
    let mut lines = content.split_inclusive('\n').peekable();

    // Preserve leading YAML frontmatter untouched.
    if let Some(first) = lines.peek().copied() {
        if trim_line_end(first).trim() == "---" {
            out.push_str(first);
            lines.next();
            for line in lines.by_ref() {
                out.push_str(line);
                let trimmed = trim_line_end(line).trim();
                if trimmed == "---" || trimmed == "..." {
                    break;
                }
            }
        }
    }

    let mut in_fence = false;
    let mut fence_marker = "";

    for line in lines {
        let trimmed = trim_line_end(line).trim_start();
        if !in_fence {
            if trimmed.starts_with("```") {
                in_fence = true;
                fence_marker = "```";
                out.push_str(line);
                continue;
            }
            if trimmed.starts_with("~~~") {
                in_fence = true;
                fence_marker = "~~~";
                out.push_str(line);
                continue;
            }
        } else {
            out.push_str(line);
            if trimmed.starts_with(fence_marker) {
                in_fence = false;
            }
            continue;
        }

        let (fixed_line, line_stats) = fix_line_preserving_inline_code(line);
        out.push_str(&fixed_line);
        stats.add_assign(line_stats);
    }

    (out, stats)
}

/// Runs `fix_content` on each non-stdin file path, writing back only if changed.
pub fn fix_paths(paths: &[String]) -> Result<FixReport> {
    let mut report = FixReport::default();
    for path in paths {
        if path == "-" {
            continue;
        }
        let original = fs::read_to_string(path).map_err(|source| HumancutError::Io {
            path: Path::new(path).to_path_buf(),
            source,
        })?;
        let (fixed, stats) = fix_content(&original);
        if fixed != original {
            fs::write(path, &fixed).map_err(|source| HumancutError::Io {
                path: Path::new(path).to_path_buf(),
                source,
            })?;
            report.files_changed += 1;
            report.invisible_chars_fixed += stats.invisible_chars_fixed;
            report.tracking_params_fixed += stats.tracking_params_fixed;
            report.curly_quotes_fixed += stats.curly_quotes_fixed;
        }
    }
    Ok(report)
}

fn trim_line_end(line: &str) -> &str {
    line.trim_end_matches(&['\r', '\n'][..])
}

fn fix_line_preserving_inline_code(line: &str) -> (String, FixStats) {
    let mut out = String::with_capacity(line.len());
    let mut stats = FixStats::default();
    let mut pos = 0;

    while pos < line.len() {
        let rest = &line[pos..];
        let Some(tick_rel) = rest.find('`') else {
            let (fixed, s) = fix_segment(rest);
            out.push_str(&fixed);
            stats.add_assign(s);
            break;
        };

        if tick_rel > 0 {
            let (fixed, s) = fix_segment(&rest[..tick_rel]);
            out.push_str(&fixed);
            stats.add_assign(s);
        }

        let tick_start = pos + tick_rel;
        let tick_count = line[tick_start..]
            .bytes()
            .take_while(|&b| b == b'`')
            .count();
        let after_open = tick_start + tick_count;

        if let Some(close_end) = find_closing_ticks(line, after_open, tick_count) {
            out.push_str(&line[tick_start..close_end]);
            pos = close_end;
        } else {
            out.push_str(&line[tick_start..after_open]);
            pos = after_open;
        }
    }

    (out, stats)
}

fn find_closing_ticks(line: &str, mut idx: usize, target_count: usize) -> Option<usize> {
    while idx < line.len() {
        let rel = line[idx..].find('`')?;
        let run_start = idx + rel;
        let run_len = line[run_start..].bytes().take_while(|&b| b == b'`').count();
        if run_len == target_count {
            return Some(run_start + run_len);
        }
        idx = run_start + run_len;
    }
    None
}

fn fix_segment(segment: &str) -> (String, FixStats) {
    let mut stats = FixStats::default();

    // 1. Strip CH-07 utm_source=chatgpt.com query parameters cleanly.
    let mut cleaned = segment.to_string();
    for (needle, replacement) in [
        ("?utm_source=chatgpt.com&", "?"),
        ("&utm_source=chatgpt.com", ""),
        ("?utm_source=chatgpt.com", ""),
    ] {
        let count = cleaned.matches(needle).count();
        if count > 0 {
            stats.tracking_params_fixed += count;
            cleaned = cleaned.replace(needle, replacement);
        }
    }

    // 2. Replace FM-07 invisible spaces and FM-05 curly quotes/apostrophes.
    let mut out = String::with_capacity(cleaned.len());
    for ch in cleaned.chars() {
        match ch {
            '\u{202F}' => {
                out.push(' ');
                stats.invisible_chars_fixed += 1;
            }
            '\u{200B}' => {
                stats.invisible_chars_fixed += 1;
            }
            '\u{201C}' | '\u{201D}' => {
                out.push('"');
                stats.curly_quotes_fixed += 1;
            }
            '\u{2019}' => {
                out.push('\'');
                stats.curly_quotes_fixed += 1;
            }
            _ => out.push(ch),
        }
    }

    (out, stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixes_prose_while_preserving_frontmatter_and_code() {
        let input = "---\ntitle: “Keep”\n---\n\n\
            Here\u{202F}is\u{200B} “text” with it’s link https://example.com?utm_source=chatgpt.com&ref=1.\n\
            Also https://example.com?a=1&utm_source=chatgpt.com and https://example.com?utm_source=chatgpt.com.\n\
            Inline `“code”\u{202F}?utm_source=chatgpt.com` stays.\n\
            ```md\n\
            “fenced”\u{200B}?utm_source=chatgpt.com\n\
            ```\n";

        let (fixed, stats) = fix_content(input);
        assert_eq!(stats.invisible_chars_fixed, 2);
        assert_eq!(stats.tracking_params_fixed, 3);
        assert_eq!(stats.curly_quotes_fixed, 3);
        assert!(fixed.starts_with("---\ntitle: “Keep”\n---\n"));
        assert!(fixed.contains("Here is \"text\" with it's link https://example.com?ref=1."));
        assert!(fixed.contains("Also https://example.com?a=1 and https://example.com."));
        assert!(fixed.contains("Inline `“code”\u{202F}?utm_source=chatgpt.com` stays."));
        assert!(fixed.contains("“fenced”\u{200B}?utm_source=chatgpt.com"));
    }

    #[test]
    fn preserves_tilde_fence_and_fixes_paths_on_disk() {
        let (fixed, stats) = fix_content("~~~\n“tilde”\u{202F}\n~~~\nClean “quote”.\n");
        assert_eq!(stats.curly_quotes_fixed, 2);
        assert_eq!(stats.invisible_chars_fixed, 0);
        assert!(fixed.contains("“tilde”\u{202F}"));
        assert!(fixed.contains("Clean \"quote\"."));

        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("humancut_fix_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        let dirty = dir.join("dirty.md");
        let clean = dir.join("clean.md");
        fs::write(
            &dirty,
            "Hi\u{202F}“world” https://x.test?utm_source=chatgpt.com\n",
        )
        .unwrap();
        fs::write(&clean, "Already clean.\n").unwrap();

        let report = fix_paths(&[
            "-".into(),
            dirty.to_string_lossy().into_owned(),
            clean.to_string_lossy().into_owned(),
        ])
        .unwrap();
        assert_eq!(report.files_changed, 1);
        assert_eq!(report.invisible_chars_fixed, 1);
        assert_eq!(report.tracking_params_fixed, 1);
        assert_eq!(report.curly_quotes_fixed, 2);
        assert_eq!(
            fs::read_to_string(&dirty).unwrap(),
            "Hi \"world\" https://x.test\n"
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
