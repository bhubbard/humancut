use regex::Regex;

use crate::error::Result;
use crate::lint::prose::{is_emoji, lint_prose};
use crate::lint::{Finding, LintOptions, Profile};
use crate::schema::{PatternCatalog, Strength};

const ALLOWED_SIZES: [f64; 5] = [40.0, 32.0, 22.0, 16.0, 13.0];

/// Lints an HTML artifact against mechanical style-kit rules, structural budgets,
/// and visible-text prose slop.
pub fn lint_html(
    file: &str,
    html: &str,
    catalog: &PatternCatalog,
    opts: &LintOptions,
) -> Result<Vec<Finding>> {
    let mut findings = Vec::new();

    // 1. Line-by-line mechanical checks (ported & expanded from noslop-lint)
    for (idx, line) in html.lines().enumerate() {
        let line_no = idx + 1;
        if let Some(c) = line.chars().find(|&c| is_emoji(c)) {
            findings.push(Finding {
                file: file.to_string(),
                line: line_no,
                pattern_id: "UI-12".into(),
                pattern_name: "Emoji in UI instead of SVG line icons".into(),
                strength: Strength::Strong,
                message: format!("emoji {c:?} found; use a 1-color SVG line icon"),
                fix: Some("Replace emoji with inline SVG line icon or plain text.".into()),
            });
        }
        if line.replace(' ', "").contains("white-space:nowrap") {
            findings.push(Finding {
                file: file.to_string(),
                line: line_no,
                pattern_id: "UI-13".into(),
                pattern_name: "white-space: nowrap overflow hazard".into(),
                strength: Strength::Strong,
                message: "white-space: nowrap can overflow on 400px viewports".into(),
                fix: Some("Let pills and boxes wrap naturally with content.".into()),
            });
        }
        if line.contains("gradient(") {
            findings.push(Finding {
                file: file.to_string(),
                line: line_no,
                pattern_id: "UI-14".into(),
                pattern_name: "CSS gradients".into(),
                strength: Strength::Strong,
                message: "CSS gradient() violates the restrained style kit".into(),
                fix: Some("Use solid surface tokens and one restrained accent color.".into()),
            });
        }
        for size in font_sizes_px(line) {
            if !ALLOWED_SIZES.contains(&size) {
                findings.push(Finding {
                    file: file.to_string(),
                    line: line_no,
                    pattern_id: "UI-11".into(),
                    pattern_name: "Font size outside the 5-size kit".into(),
                    strength: Strength::Strong,
                    message: format!("font-size {size}px; allowed sizes are 40, 32, 22, 16, 13"),
                    fix: Some("Use only 40px, 32px, 22px, 16px, or 13px.".into()),
                });
            }
        }
    }

    // 2. Structural budget checks
    let lower = html.to_ascii_lowercase();
    let has_meta = lower.contains("class=\"meta\"")
        || lower.contains("class='meta'")
        || lower.contains("<header");
    if !has_meta {
        findings.push(Finding {
            file: file.to_string(),
            line: 1,
            pattern_id: "UI-02".into(),
            pattern_name: "Missing context header or buried ask".into(),
            strength: Strength::Strong,
            message: "missing .meta header line or <header> element".into(),
            fix: Some("Add a <=15-word .meta header (what, from whom, to whom, date).".into()),
        });
    } else if let Ok(meta_re) = Regex::new(r#"(?is)<div\s+class=["']meta["'][^>]*>(.*?)</div>"#) {
        if let Some(cap) = meta_re.captures(html) {
            if let Some(inner) = cap.get(1) {
                let text = extract_visible_text(inner.as_str());
                let words = text
                    .split_whitespace()
                    .filter(|w| w.chars().any(|c| c.is_alphanumeric()))
                    .count();
                if words > 18 {
                    let line = html[..inner.start()].lines().count().max(1);
                    findings.push(Finding {
                        file: file.to_string(),
                        line,
                        pattern_id: "UI-02".into(),
                        pattern_name: "Missing context header or buried ask".into(),
                        strength: Strength::Medium,
                        message: format!(".meta header has {words} words (keep <= 15 words)"),
                        fix: Some(
                            "Shorten header to <=15 words: what, from whom, to whom, date.".into(),
                        ),
                    });
                }
            }
        }
    }

    let is_multi_screen_form = lower.contains("class=\"slide\"")
        || lower.contains("class='slide'")
        || lower.contains("class=\"step\"")
        || lower.contains("class='step'");

    if !is_multi_screen_form {
        let section_count = lower.matches("<section").count();
        let h2_count = lower.matches("<h2").count();
        if section_count > 4 {
            findings.push(Finding {
                file: file.to_string(),
                line: 1,
                pattern_id: "UI-07".into(),
                pattern_name: "More than 4 sections".into(),
                strength: Strength::Strong,
                message: format!("{section_count} <section> blocks found (max 4)"),
                fix: Some("Cut to at most 4 sections that support this week's action.".into()),
            });
        } else if section_count == 0 && h2_count > 4 {
            findings.push(Finding {
                file: file.to_string(),
                line: 1,
                pattern_id: "UI-07".into(),
                pattern_name: "More than 4 sections".into(),
                strength: Strength::Strong,
                message: format!("{h2_count} <h2> headings found (max 4 sections)"),
                fix: Some("Cut to at most 4 sections that support this week's action.".into()),
            });
        }

        if let Ok(tiles_re) =
            Regex::new(r#"(?is)<div\s+class=["']tiles["'][^>]*>(.*?)</div>\s*</div>"#)
        {
            if let Some(cap) = tiles_re.captures(html) {
                if let Some(body) = cap.get(1) {
                    let num_count = body
                        .as_str()
                        .to_ascii_lowercase()
                        .matches("class=\"num\"")
                        .count()
                        + body
                            .as_str()
                            .to_ascii_lowercase()
                            .matches("class='num'")
                            .count();
                    if num_count > 4 {
                        let line = html[..body.start()].lines().count().max(1);
                        findings.push(Finding {
                            file: file.to_string(),
                            line,
                            pattern_id: "UI-05".into(),
                            pattern_name: "More than 4 top numbers or repeated numbers".into(),
                            strength: Strength::Medium,
                            message: format!("{num_count} top KPI .num tiles found (max 4)"),
                            fix: Some("Keep at most 4 top KPI numbers.".into()),
                        });
                    }
                }
            }
        }
    }

    let table_count = lower.matches("<table").count();
    if table_count > 1 {
        findings.push(Finding {
            file: file.to_string(),
            line: 1,
            pattern_id: "UI-09".into(),
            pattern_name: "More than 1 table or duplicate list".into(),
            strength: Strength::Medium,
            message: format!("{table_count} <table> elements found (max 1)"),
            fix: Some("Keep at most 1 table per page.".into()),
        });
    }

    if let Ok(list_re) = Regex::new(r"(?is)<(?:ul|ol)\b[^>]*>(.*?)</(?:ul|ol)>") {
        for m in list_re.captures_iter(html) {
            if let Some(body) = m.get(1) {
                let items = body.as_str().to_ascii_lowercase().matches("<li").count();
                if items > 5 {
                    let line = html[..m.get(0).map(|x| x.start()).unwrap_or(0)]
                        .lines()
                        .count()
                        .max(1);
                    findings.push(Finding {
                        file: file.to_string(),
                        line,
                        pattern_id: "UI-08".into(),
                        pattern_name: "Cards or lists with more than 5 items".into(),
                        strength: Strength::Medium,
                        message: format!("list has {items} <li> items (max 5)"),
                        fix: Some("Keep at most 5 items per card or list.".into()),
                    });
                }
            }
        }
    }

    if let Ok(grid_re) = Regex::new(r"(?i)repeat\(\s*(\d+)\s*,") {
        for cap in grid_re.captures_iter(html) {
            if let Some(m) = cap.get(1) {
                if let Ok(cols) = m.as_str().parse::<usize>() {
                    if cols > 6 {
                        let line_idx = html[..m.start()].lines().count().saturating_sub(1);
                        let line_text = html.lines().nth(line_idx).unwrap_or("");
                        if line_text.to_ascii_lowercase().contains("waffle") {
                            continue;
                        }
                        findings.push(Finding {
                            file: file.to_string(),
                            line: line_idx + 1,
                            pattern_id: "UI-10".into(),
                            pattern_name: "Grid with more than 6 columns".into(),
                            strength: Strength::Medium,
                            message: format!("CSS grid repeat({cols}, ...) exceeds 6 columns"),
                            fix: Some("Use <= 6 columns or a wrapping list/timeline.".into()),
                        });
                    }
                }
            }
        }
    }

    // 3. Visible-text prose check (strip <style>, <script>, <svg>, comments, and HTML tags)
    let visible = extract_visible_text(html);
    if let Ok(raw_md_re) = Regex::new(r"(?:\*\*[^*\n]{2,40}\*\*|(?m)^\s*##\s+\S)") {
        for (i, line) in visible.lines().enumerate() {
            if let Some(m) = raw_md_re.find(line) {
                findings.push(Finding {
                    file: file.to_string(),
                    line: i + 1,
                    pattern_id: "FM-09".into(),
                    pattern_name: "Raw Markdown in the wrong place".into(),
                    strength: Strength::Medium,
                    message: format!("unrendered Markdown {:?} in HTML text", m.as_str()),
                    fix: Some("Render proper HTML tags (<strong>) or remove raw syntax.".into()),
                });
            }
        }
    }
    let prose_findings = lint_prose(file, &visible, catalog, Profile::Prose, opts)?;
    for f in prose_findings {
        if f.strength >= Strength::Medium {
            findings.push(f);
        }
    }

    Ok(findings)
}

fn font_sizes_px(line: &str) -> Vec<f64> {
    let mut sizes = Vec::new();
    let mut rest = line;
    while let Some(i) = rest.find("font-size") {
        rest = &rest[i + "font-size".len()..];
        let after = rest.trim_start_matches(|c: char| c == ':' || c.is_whitespace());
        let value: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        if !value.is_empty() && after[value.len()..].starts_with("px") {
            if let Ok(n) = value.parse() {
                sizes.push(n);
            }
        }
    }
    sizes
}

/// Strips `<style>`, `<script>`, `<svg>`, HTML comments, and tags while preserving line count.
pub fn extract_visible_text(html: &str) -> String {
    let mut s = html.to_string();
    for tag in ["style", "script", "svg"] {
        let pat = format!(r"(?is)<{tag}\b[^>]*>.*?</{tag}>");
        if let Ok(re) = Regex::new(&pat) {
            s = re
                .replace_all(&s, |caps: &regex::Captures| {
                    let newlines = caps
                        .get(0)
                        .map(|m| m.as_str().matches('\n').count())
                        .unwrap_or(0);
                    "\n".repeat(newlines)
                })
                .into_owned();
        }
    }
    if let Ok(comment_re) = Regex::new(r"(?s)<!--.*?-->") {
        s = comment_re
            .replace_all(&s, |caps: &regex::Captures| {
                let newlines = caps
                    .get(0)
                    .map(|m| m.as_str().matches('\n').count())
                    .unwrap_or(0);
                "\n".repeat(newlines)
            })
            .into_owned();
    }
    if let Ok(tag_re) = Regex::new(r"<[^>]+>") {
        s = tag_re.replace_all(&s, " ").into_owned();
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::load_embedded_catalog;

    #[test]
    fn catches_sloppy_html_tokens() {
        let html = "<div class=\"meta\">Report</div>\n<h1 style=\"font-size: 44px\">Hi 🚀</h1>\n<style>.x{background:linear-gradient(red,blue);white-space:nowrap}</style>";
        let catalog = load_embedded_catalog().unwrap();
        let findings = lint_html("bad.html", html, &catalog, &LintOptions::default()).unwrap();
        assert!(findings.iter().any(|f| f.pattern_id == "UI-11"));
        assert!(findings.iter().any(|f| f.pattern_id == "UI-12"));
        assert!(findings.iter().any(|f| f.pattern_id == "UI-13"));
        assert!(findings.iter().any(|f| f.pattern_id == "UI-14"));
    }

    #[test]
    fn catches_top_num_limit_h2_limit_meta_length_and_raw_markdown() {
        let html = "<div class=\"meta\">This header is way too long and rambles on with twenty five words explaining everything about the team and the quarter and the meeting</div>\n<div class=\"tiles\"><div class=\"num\">1</div><div class=\"num\">2</div><div class=\"num\">3</div><div class=\"num\">4</div><div class=\"num\">5</div></div>\n<h2>One</h2><h2>Two</h2><h2>Three</h2><h2>Four</h2><h2>Five</h2>\n<p>Ship **faster** today.</p>";
        let catalog = load_embedded_catalog().unwrap();
        let findings = lint_html("bad.html", html, &catalog, &LintOptions::default()).unwrap();
        assert!(
            findings.iter().any(|f| f.pattern_id == "UI-02"),
            "{findings:?}"
        );
        assert!(
            findings.iter().any(|f| f.pattern_id == "UI-05"),
            "{findings:?}"
        );
        assert!(
            findings.iter().any(|f| f.pattern_id == "UI-07"),
            "{findings:?}"
        );
        assert!(
            findings.iter().any(|f| f.pattern_id == "FM-09"),
            "{findings:?}"
        );
    }

    #[test]
    fn catches_ui08_ui09_ui10_and_exempts_waffle() {
        let html = "\
<div class=\"meta\">Q3 Status</div>
<ul><li>1</li><li>2</li><li>3</li><li>4</li><li>5</li><li>6</li></ul>
<table><tr><td>A</td></tr></table>
<table><tr><td>B</td></tr></table>
<style>
.bad-grid { grid-template-columns: repeat(8, 1fr); }
.waffle { grid-template-columns: repeat(10, 1fr); }
</style>";
        let catalog = load_embedded_catalog().unwrap();
        let findings = lint_html("grid.html", html, &catalog, &LintOptions::default()).unwrap();

        assert!(findings.iter().any(|f| f.pattern_id == "UI-08"));
        assert!(findings.iter().any(|f| f.pattern_id == "UI-09"));
        let ui10: Vec<_> = findings
            .iter()
            .filter(|f| f.pattern_id == "UI-10")
            .collect();
        assert_eq!(
            ui10.len(),
            1,
            "expected only .bad-grid to trigger UI-10, not .waffle: {ui10:?}"
        );
    }
}
