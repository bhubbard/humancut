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
