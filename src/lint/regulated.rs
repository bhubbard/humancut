use regex::Regex;

use crate::lint::html::extract_visible_text;
use crate::lint::Finding;
use crate::schema::Strength;

/// Runs compliance checks for `--profile regulated` (legal/medical/bilingual pages).
pub fn lint_regulated(file: &str, content: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let visible = extract_visible_text(content);
    let lower = visible.to_ascii_lowercase();

    let has_disclosure = [
        "disclaimer",
        "attorney advertising",
        "prior results",
        "disclosure",
        "license",
        "bar #",
        "aviso legal",
        "publicidad de abogado",
    ]
    .iter()
    .any(|kw| lower.contains(kw));

    if !has_disclosure {
        findings.push(Finding {
            file: file.to_string(),
            line: 1,
            pattern_id: "UI-15".into(),
            pattern_name: "Missing required disclosure on regulated page".into(),
            strength: Strength::Strong,
            message: "no visible disclosure, disclaimer, or license notice detected".into(),
            fix: Some("Keep required disclosures visible in 13px text on the page.".into()),
        });
    }

    if let Ok(re) = Regex::new(
        r"(?i)\b(?:guaranteed|guarantee|100%\s+success|always\s+win|best\s+lawyer|best\s+attorney|best\s+results|#1\s+(?:firm|lawyer|doctor|clinic))\b",
    ) {
        for (idx, line) in visible.lines().enumerate() {
            if let Some(m) = re.find(line) {
                let line_lower = line.to_ascii_lowercase();
                let is_negated_disclaimer = line_lower.contains("do not guarantee")
                    || line_lower.contains("does not guarantee")
                    || line_lower.contains("cannot guarantee")
                    || line_lower.contains("no guarantee")
                    || line_lower.contains("not a guarantee");
                let has_source = line_lower.contains("source:")
                    || line_lower.contains("according to")
                    || line_lower.contains("per ");
                if !has_source && !is_negated_disclaimer {
                    findings.push(Finding {
                        file: file.to_string(),
                        line: idx + 1,
                        pattern_id: "UI-16".into(),
                        pattern_name: "Unverifiable claims or superlatives".into(),
                        strength: Strength::Strong,
                        message: format!("unsourced regulated claim {:?}", m.as_str()),
                        fix: Some(
                            "Remove guarantees/superlatives or cite a verifiable source.".into(),
                        ),
                    });
                }
            }
        }
    }

    findings
}
