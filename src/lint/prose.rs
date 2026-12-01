use regex::Regex;

use crate::error::{HumancutError, Result};
use crate::lint::{Finding, LintOptions, Profile};
use crate::schema::{LintMode, Pattern, PatternCatalog, Strength};

/// Strips YAML frontmatter, fenced code blocks, inline code, URLs, and blockquotes
/// while keeping exact 1-based line numbers intact.
pub fn preprocess_prose(input: &str) -> Vec<String> {
    let lines: Vec<&str> = input.lines().collect();
    let mut out = Vec::with_capacity(lines.len());

    let mut idx = 0;
    // Strip leading YAML frontmatter if present
    if lines.first().map(|l| l.trim()) == Some("---") {
        out.push(String::new());
        idx = 1;
        while idx < lines.len() {
            let trimmed = lines[idx].trim();
            out.push(String::new());
            idx += 1;
            if trimmed == "---" || trimmed == "..." {
                break;
            }
        }
    }

    let mut in_fence = false;
    let mut fence_marker = "";

    let inline_code_re = Regex::new(r"`[^`]*`").ok();
    let md_link_re = Regex::new(r"\[([^\]]+)\]\([^)]+\)").ok();
    let url_re = Regex::new(r"https?://\S+").ok();

    while idx < lines.len() {
        let line = lines[idx];
        let trimmed = line.trim_start();
        if !in_fence {
            if trimmed.starts_with("```") {
                in_fence = true;
                fence_marker = "```";
                out.push(String::new());
                idx += 1;
                continue;
            } else if trimmed.starts_with("~~~") {
                in_fence = true;
                fence_marker = "~~~";
                out.push(String::new());
                idx += 1;
                continue;
            }
        } else {
            out.push(String::new());
            if trimmed.starts_with(fence_marker) {
                in_fence = false;
            }
            idx += 1;
            continue;
        }

        // Skip blockquotes so quoted passages are not flagged
        if trimmed.starts_with('>') {
            out.push(String::new());
            idx += 1;
            continue;
        }

        let mut cleaned = line.to_string();
        if let Some(re) = &inline_code_re {
            cleaned = re.replace_all(&cleaned, " ").into_owned();
        }
        if let Some(re) = &md_link_re {
            cleaned = re.replace_all(&cleaned, "$1").into_owned();
        }
        if let Some(re) = &url_re {
            cleaned = re.replace_all(&cleaned, " ").into_owned();
        }
        out.push(cleaned);
        idx += 1;
    }

    out
}

/// Lints Markdown or plain prose against pattern matchers and built-in checks.
pub fn lint_prose(
    file: &str,
    content: &str,
    catalog: &PatternCatalog,
    profile: Profile,
    opts: &LintOptions,
) -> Result<Vec<Finding>> {
    let lines = preprocess_prose(content);
    let active_scopes = profile.scopes();
    let mut findings = Vec::new();

    let paragraphs = split_paragraphs(&lines);

    for (_, pat) in catalog.all_patterns() {
        if !pat.scopes.iter().any(|s| active_scopes.contains(s)) {
            continue;
        }
        let Some(spec) = &pat.lint else {
            continue;
        };
        match spec.mode {
            LintMode::AnyPhrase => {
                for (i, line) in lines.iter().enumerate() {
                    if line.trim().is_empty() {
                        continue;
                    }
                    let lower = line.to_ascii_lowercase();
                    for phrase in &spec.phrases {
                        if contains_phrase(&lower, &phrase.to_ascii_lowercase()) {
                            findings.push(make_finding(
                                file,
                                i + 1,
                                pat,
                                format!("matched phrase {phrase:?}"),
                            ));
                            break;
                        }
                    }
                }
            }
            LintMode::AnyRegex => {
                for raw in &spec.regexes {
                    let re = Regex::new(raw).map_err(|source| HumancutError::Regex {
                        pattern_id: pat.id.clone(),
                        source,
                    })?;
                    for (i, line) in lines.iter().enumerate() {
                        if line.trim().is_empty() {
                            continue;
                        }
                        if let Some(m) = re.find(line) {
                            findings.push(make_finding(
                                file,
                                i + 1,
                                pat,
                                format!("matched {:?}", m.as_str()),
                            ));
                        }
                    }
                }
            }
            LintMode::ClusterPhrases => {
                let threshold = spec.min_per_paragraph.unwrap_or(2);
                for (start_line, para) in &paragraphs {
                    let lower = para.to_ascii_lowercase();
                    let mut hits = Vec::new();
                    for phrase in &spec.phrases {
                        if contains_phrase(&lower, &phrase.to_ascii_lowercase()) {
                            hits.push(phrase.as_str());
                        }
                    }
                    if hits.len() >= threshold {
                        findings.push(make_finding(
                            file,
                            *start_line,
                            pat,
                            format!(
                                "cluster of {} AI-heavy terms ({})",
                                hits.len(),
                                hits.join(", ")
                            ),
                        ));
                    }
                }
            }
            LintMode::Builtin => {
                if let Some(tag) = &spec.builtin {
                    run_builtin_prose(
                        file,
                        tag,
                        pat,
                        &lines,
                        &paragraphs,
                        profile,
                        opts,
                        &mut findings,
                    );
                }
            }
        }
    }

    Ok(findings)
}

#[allow(clippy::too_many_arguments)]
fn run_builtin_prose(
    file: &str,
    tag: &str,
    pat: &Pattern,
    lines: &[String],
    paragraphs: &[(usize, String)],
    profile: Profile,
    opts: &LintOptions,
    findings: &mut Vec<Finding>,
) {
    match tag {
        "em_dash_overuse" if !opts.allow_dashes => {
            for (start_line, para) in paragraphs {
                let count = para.matches('—').count()
                    + para.matches('–').count()
                    + para.matches(" -- ").count();
                if count >= opts.max_em_dashes.max(2) {
                    findings.push(make_finding(
                        file,
                        *start_line,
                        pat,
                        format!("{count} em/en dashes in one paragraph"),
                    ));
                }
            }
        }
        "bold_label_list" => {
            if let Ok(re) = Regex::new(r"^\s*[-*]\s+\*\*[^*]+:\*\*") {
                let mut run_start: Option<usize> = None;
                let mut run_len = 0usize;
                for (i, line) in lines.iter().enumerate() {
                    if re.is_match(line) {
                        if run_start.is_none() {
                            run_start = Some(i + 1);
                        }
                        run_len += 1;
                    } else {
                        if let Some(start) = run_start {
                            if run_len >= 2 {
                                findings.push(make_finding(
                                    file,
                                    start,
                                    pat,
                                    format!("{run_len} consecutive bold-label bullets"),
                                ));
                            }
                        }
                        run_start = None;
                        run_len = 0;
                    }
                }
                if let Some(start) = run_start {
                    if run_len >= 2 {
                        findings.push(make_finding(
                            file,
                            start,
                            pat,
                            format!("{run_len} consecutive bold-label bullets"),
                        ));
                    }
                }
            }
        }
        "title_case_heading" => {
            let stop = [
                "a", "an", "and", "as", "at", "but", "by", "for", "in", "of", "on", "or", "the",
                "to", "vs",
            ];
            for (i, line) in lines.iter().enumerate() {
                let trimmed = line.trim();
                if !trimmed.starts_with('#') {
                    continue;
                }
                let heading = trimmed.trim_start_matches('#').trim();
                let words: Vec<&str> = heading.split_whitespace().collect();
                if words.len() < 4 {
                    continue;
                }
                let content_words: Vec<&str> = words
                    .iter()
                    .copied()
                    .filter(|w| {
                        let clean = w
                            .trim_matches(|c: char| !c.is_alphanumeric())
                            .to_ascii_lowercase();
                        !clean.is_empty() && !stop.contains(&clean.as_str())
                    })
                    .collect();
                if content_words.len() < 3 {
                    continue;
                }
                let capitalized = content_words
                    .iter()
                    .filter(|w| w.chars().next().is_some_and(|c| c.is_uppercase()))
                    .count();
                if capitalized * 5 >= content_words.len() * 4 {
                    findings.push(make_finding(
                        file,
                        i + 1,
                        pat,
                        format!("Title Case heading {heading:?}; use sentence case"),
                    ));
                }
            }
        }
        "emoji_bullet" => {
            for (i, line) in lines.iter().enumerate() {
                let trimmed = line.trim_start();
                let target = trimmed
                    .strip_prefix("- ")
                    .or_else(|| trimmed.strip_prefix("* "))
                    .or_else(|| {
                        if trimmed.starts_with('#') {
                            Some(trimmed.trim_start_matches('#').trim_start())
                        } else {
                            None
                        }
                    });
                if let Some(rest) = target {
                    if let Some(c) = rest.chars().find(|&c| is_emoji(c)) {
                        findings.push(make_finding(
                            file,
                            i + 1,
                            pat,
                            format!("emoji {c:?} used as bullet/heading decoration"),
                        ));
                    }
                }
            }
        }
        "exclamation_inflation" => {
            for (i, line) in lines.iter().enumerate() {
                if line.contains("!!") {
                    findings.push(make_finding(
                        file,
                        i + 1,
                        pat,
                        "double exclamation mark '!!'".into(),
                    ));
                }
            }
        }
        "curly_quotes" => {
            let mut total = 0usize;
            let mut first_line = 1usize;
            for (i, line) in lines.iter().enumerate() {
                let c = line.chars().filter(|&ch| ch == '“' || ch == '”').count();
                if c > 0 && total == 0 {
                    first_line = i + 1;
                }
                total += c;
            }
            if total >= 4 {
                findings.push(make_finding(
                    file,
                    first_line,
                    pat,
                    format!("{total} curly quotation marks in plain text"),
                ));
            }
        }
        "placeholder_brackets" => {
            if let Ok(re) = Regex::new(
                r"(?i)\[(?:company name|your name|insert [^\]]+|todo[^\]]*|placeholder[^\]]*)\]",
            ) {
                for (i, line) in lines.iter().enumerate() {
                    if let Some(m) = re.find(line) {
                        findings.push(make_finding(
                            file,
                            i + 1,
                            pat,
                            format!("unfilled placeholder {:?}", m.as_str()),
                        ));
                    }
                }
            }
        }
        "hashtag_wall" if profile == Profile::Social => {
            if let Ok(re) = Regex::new(r"(?i)(?:^|\s)#[a-z][a-z0-9_]+") {
                for (start_line, para) in paragraphs {
                    let count = re.find_iter(para).count();
                    if count >= 4 {
                        findings.push(make_finding(
                            file,
                            *start_line,
                            pat,
                            format!("hashtag wall ({count} hashtags)"),
                        ));
                    }
                }
            }
        }
        "invisible_chars" => {
            for (i, line) in lines.iter().enumerate() {
                if line.contains('\u{202F}') {
                    findings.push(make_finding(
                        file,
                        i + 1,
                        pat,
                        "narrow no-break space (U+202F) left from chat copy-paste".into(),
                    ));
                } else if line.contains('\u{200B}') {
                    findings.push(make_finding(
                        file,
                        i + 1,
                        pat,
                        "zero-width space (U+200B) left from chat copy-paste".into(),
                    ));
                }
            }
        }
        "unicode_fancy_font" => {
            for (i, line) in lines.iter().enumerate() {
                if let Some(c) = line
                    .chars()
                    .find(|&ch| matches!(ch as u32, 0x1D400..=0x1D7FF))
                {
                    findings.push(make_finding(
                        file,
                        i + 1,
                        pat,
                        format!("Unicode mathematical font character {c:?} used as fake styling"),
                    ));
                }
            }
        }
        "repeated_sentence_openings" => {
            if let Ok(sent_re) = Regex::new(r"[.!?]+\s+") {
                for (start_line, para) in paragraphs {
                    let mut prev_word = String::new();
                    let mut run = 0usize;
                    for sent in sent_re.split(para) {
                        let first = sent
                            .split_whitespace()
                            .next()
                            .unwrap_or("")
                            .trim_matches(|c: char| !c.is_alphabetic())
                            .to_ascii_lowercase();
                        if first.is_empty() {
                            continue;
                        }
                        if first == prev_word {
                            run += 1;
                            if run == 3 {
                                findings.push(make_finding(
                                    file,
                                    *start_line,
                                    pat,
                                    format!("3+ consecutive sentences start with {:?}", first),
                                ));
                                break;
                            }
                        } else {
                            prev_word = first;
                            run = 1;
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// Checks if a character is an emoji symbol.
pub fn is_emoji(c: char) -> bool {
    matches!(
        c as u32,
        0x1F300..=0x1FAFF | 0x2600..=0x27BF | 0x1F000..=0x1F2FF | 0xFE0F
    )
}

fn split_paragraphs(lines: &[String]) -> Vec<(usize, String)> {
    let mut result = Vec::new();
    let mut start: Option<usize> = None;
    let mut buf = Vec::new();

    for (i, line) in lines.iter().enumerate() {
        if line.trim().is_empty() {
            if let Some(s) = start.take() {
                result.push((s, buf.join(" ")));
                buf.clear();
            }
        } else {
            if start.is_none() {
                start = Some(i + 1);
            }
            buf.push(line.trim());
        }
    }
    if let Some(s) = start {
        result.push((s, buf.join(" ")));
    }
    result
}

fn contains_phrase(haystack_lower: &str, needle_lower: &str) -> bool {
    let mut start = 0;
    while let Some(pos) = haystack_lower[start..].find(needle_lower) {
        let abs = start + pos;
        let before_ok = abs == 0
            || !haystack_lower[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric());
        let after_idx = abs + needle_lower.len();
        let after_ok = after_idx == haystack_lower.len()
            || !haystack_lower[after_idx..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        start = abs + needle_lower.len();
    }
    false
}

fn make_finding(file: &str, line: usize, pat: &Pattern, message: String) -> Finding {
    Finding {
        file: file.to_string(),
        line,
        pattern_id: pat.id.clone(),
        pattern_name: pat.name.clone(),
        strength: pat.strength,
        message,
        fix: Some(pat.better.clone()),
    }
}

/// Convenience helper for checking if a strength meets threshold.
pub fn meets_threshold(s: Strength, min: Strength) -> bool {
    s >= min
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::load_embedded_catalog;

    #[test]
    fn ignores_code_blocks_and_blockquotes() {
        let md = "---\ntitle: Test\n---\n\n```md\nIt's not just a feature; it's a revolution. Let that sink in.\n```\n\n> Great question! Here is an overview.\n\nThis paragraph is plain and direct.\n";
        let catalog = load_embedded_catalog().unwrap();
        let findings = lint_prose(
            "test.md",
            md,
            &catalog,
            Profile::Prose,
            &LintOptions::default(),
        )
        .unwrap();
        assert!(findings.is_empty(), "unexpected findings: {findings:?}");
    }

    #[test]
    fn flags_strong_tells_and_clusters() {
        let md = "It's not just a tool; it's a paradigm shift.\n\nLet's delve into the intricate tapestry of this evolving landscape.\n";
        let catalog = load_embedded_catalog().unwrap();
        let findings = lint_prose(
            "test.md",
            md,
            &catalog,
            Profile::Prose,
            &LintOptions::default(),
        )
        .unwrap();
        assert!(findings.iter().any(|f| f.pattern_id == "ST-01"));
        assert!(findings.iter().any(|f| f.pattern_id == "VO-01"));
    }

    #[test]
    fn allow_dashes_suppresses_ry03() {
        let md = "The policy — announced Monday — affects three teams — and starts Friday.\n";
        let catalog = load_embedded_catalog().unwrap();
        let default_findings = lint_prose(
            "test.md",
            md,
            &catalog,
            Profile::Prose,
            &LintOptions::default(),
        )
        .unwrap();
        assert!(default_findings.iter().any(|f| f.pattern_id == "RY-03"));

        let opts = LintOptions {
            allow_dashes: true,
            ..LintOptions::default()
        };
        let allowed_findings = lint_prose("test.md", md, &catalog, Profile::Prose, &opts).unwrap();
        assert!(!allowed_findings.iter().any(|f| f.pattern_id == "RY-03"));
    }

    #[test]
    fn catches_citation_debris_invisible_chars_fancy_font_and_repeated_openers() {
        let catalog = load_embedded_catalog().unwrap();
        let md = "See report (turn0search0) with utm_source=chatgpt.com.\n\nRevenue grew 12%\u{202F}this week.\n\n\u{1D413}\u{1D421}\u{1D422}\u{1D42C} is fake bold.\n\nShe noted the door. She noted the lock. She filed both away.\n";
        let findings = lint_prose(
            "test.md",
            md,
            &catalog,
            Profile::Prose,
            &LintOptions::default(),
        )
        .unwrap();
        assert!(
            findings.iter().any(|f| f.pattern_id == "CH-07"),
            "{findings:?}"
        );
        assert!(
            findings.iter().any(|f| f.pattern_id == "FM-07"),
            "{findings:?}"
        );
        assert!(
            findings.iter().any(|f| f.pattern_id == "FM-08"),
            "{findings:?}"
        );
        assert!(
            findings.iter().any(|f| f.pattern_id == "RY-02"),
            "{findings:?}"
        );

        // 2 consecutive sentences starting with the same word should NOT trigger RY-02
        let two_only = "She noted the door. She filed it away.\n";
        let two_findings = lint_prose(
            "ok.md",
            two_only,
            &catalog,
            Profile::Prose,
            &LintOptions::default(),
        )
        .unwrap();
        assert!(!two_findings.iter().any(|f| f.pattern_id == "RY-02"));
    }

    #[test]
    fn catches_st11_in10_so06_to_so09_curly_quotes_placeholders_and_ignore_patterns() {
        let catalog = load_embedded_catalog().unwrap();
        let social_md = "\
Not a prompt. Not a wrapper. A tool.\n\
Everything you need to know about shipping.\n\
How we cut latency. A thread 🧵\n\
P.S. Repost this to help a founder.\n\
Thanks for sharing, this is gold.\n\
Everyone says email is dead. They're wrong.\n\
“Quoted” and “repeated” text for [Company Name].\n";

        let findings = lint_prose(
            "post.md",
            social_md,
            &catalog,
            Profile::Social,
            &LintOptions::default(),
        )
        .unwrap();

        for expected in [
            "ST-11", "IN-10", "SO-06", "SO-07", "SO-08", "SO-09", "FM-05", "CH-03",
        ] {
            assert!(
                findings.iter().any(|f| f.pattern_id == expected),
                "expected {expected} in {findings:?}"
            );
        }

        // Verify <4 curly quotes does not trigger FM-05
        let two_quotes = lint_prose(
            "ok.md",
            "Only “two” quotes here.\n",
            &catalog,
            Profile::Prose,
            &LintOptions::default(),
        )
        .unwrap();
        assert!(!two_quotes.iter().any(|f| f.pattern_id == "FM-05"));

        // Verify ignore_patterns in lint_content suppresses ST-11 and IN-10
        let filtered = crate::lint::lint_content(
            "post.md",
            social_md,
            &catalog,
            &LintOptions {
                profile: Profile::Social,
                ignore_patterns: vec!["st-11".into(), "IN-10".into()],
                ..LintOptions::default()
            },
        )
        .unwrap();
        assert!(!filtered.iter().any(|f| f.pattern_id == "ST-11"));
        assert!(!filtered.iter().any(|f| f.pattern_id == "IN-10"));
        assert!(filtered.iter().any(|f| f.pattern_id == "SO-08"));
    }
}
