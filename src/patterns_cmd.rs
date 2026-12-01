use crate::build::load_embedded_catalog;
use crate::error::{HumancutError, Result};
use crate::schema::{Scope, Strength};

/// Lists patterns filtered by optional category prefix, strength, or scope.
pub fn list_patterns(
    category: Option<&str>,
    strength: Option<Strength>,
    scope: Option<Scope>,
) -> Result<String> {
    let catalog = load_embedded_catalog()?;
    let mut lines = Vec::new();
    for (cat, pat) in catalog.all_patterns() {
        if let Some(c) = category {
            if !cat.id.eq_ignore_ascii_case(c) && !cat.prefix.eq_ignore_ascii_case(c) {
                continue;
            }
        }
        if let Some(s) = strength {
            if pat.strength != s {
                continue;
            }
        }
        if let Some(sc) = scope {
            if !pat.scopes.contains(&sc) {
                continue;
            }
        }
        lines.push(format!(
            "{}  [{:<6}]  {} — {}",
            pat.id,
            pat.strength.as_str(),
            pat.name,
            pat.description
        ));
    }
    Ok(lines.join("\n"))
}

/// Shows full details for a single pattern ID.
pub fn show_pattern(id: &str) -> Result<String> {
    let catalog = load_embedded_catalog()?;
    let (cat, pat) = catalog
        .find_by_id(id)
        .ok_or_else(|| HumancutError::NotFound(format!("pattern {id:?} not found")))?;

    let scopes = pat
        .scopes
        .iter()
        .map(|s| s.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let mut out = format!(
        "{} — {}\nCategory: {} ({})\nStrength: {}\nScopes:   {}\n\n{}\n\nBad:    {}\nBetter: {}\n",
        pat.id,
        pat.name,
        cat.name,
        cat.prefix,
        pat.strength.as_str(),
        scopes,
        pat.description,
        pat.bad,
        pat.better
    );
    if !pat.exceptions.is_empty() {
        out.push_str(&format!(
            "\nWhen not to act: {}\n",
            pat.exceptions.join(" ")
        ));
    }
    if !pat.sources.is_empty() {
        out.push_str(&format!("Sources: {}\n", pat.sources.join(", ")));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_patterns_filters_by_category_strength_and_scope() {
        let by_cat = list_patterns(Some("ST"), None, None).unwrap();
        assert!(by_cat.contains("ST-01"));
        assert!(!by_cat.contains("CH-01"));

        let by_strength = list_patterns(Some("ST"), Some(Strength::Strong), None).unwrap();
        assert!(by_strength.contains("ST-01"));
        assert!(by_strength.contains("[strong]"));
        assert!(!by_strength.contains("[weak  ]"));

        let by_scope = list_patterns(None, None, Some(Scope::Social)).unwrap();
        assert!(by_scope.contains("SO-01"));
        assert!(!by_scope.contains("UI-01"));
    }

    #[test]
    fn show_pattern_returns_existing_and_not_found_for_missing() {
        let ok = show_pattern("ST-01").unwrap();
        assert!(ok.contains("ST-01 — Not X, but Y"));
        assert!(ok.contains("Bad:"));
        assert!(ok.contains("Better:"));

        let err = show_pattern("ZZ-99").unwrap_err();
        assert!(matches!(err, HumancutError::NotFound(_)));
    }
}
