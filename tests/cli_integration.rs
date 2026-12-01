use std::path::Path;
use std::process::Command;

use humancut::build::load_embedded_catalog;
use humancut::lint::{format_findings, lint_content, LintOptions, OutputFormat, Profile};
use humancut::patterns_cmd::{list_patterns, show_pattern};
use humancut::validate::run_validate;

#[test]
fn validate_sync_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let summary = run_validate(root, true).expect("package validation and sync must pass");
    assert!(summary.pattern_count >= 70);
    assert!(summary.root_skill_words <= 3500);
    assert!(summary.audit_skill_words <= 2500);
    assert!(summary.page_skill_words <= 3500);
}

#[test]
fn sloppy_and_clean_prose_fixtures() {
    let bin = env!("CARGO_BIN_EXE_humancut");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let fail_out = Command::new(bin)
        .args(["lint", "examples/sloppy-prose.md"])
        .current_dir(root)
        .output()
        .expect("run lint on sloppy-prose.md");
    assert_eq!(fail_out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&fail_out.stdout);
    assert!(stdout.contains("ST-01"), "expected ST-01 in:\n{stdout}");
    assert!(stdout.contains("CH-01"), "expected CH-01 in:\n{stdout}");
    assert!(stdout.contains("VO-01"), "expected VO-01 in:\n{stdout}");
    assert!(stdout.contains("FM-01"), "expected FM-01 in:\n{stdout}");

    let pass_out = Command::new(bin)
        .args(["lint", "examples/clean-prose.md"])
        .current_dir(root)
        .output()
        .expect("run lint on clean-prose.md");
    assert_eq!(
        pass_out.status.code(),
        Some(0),
        "clean-prose.md should pass, got:\n{}",
        String::from_utf8_lossy(&pass_out.stdout)
    );
}

#[test]
fn sloppy_and_fixed_dashboard_fixtures() {
    let bin = env!("CARGO_BIN_EXE_humancut");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let fail_out = Command::new(bin)
        .args(["lint", "examples/sloppy-dashboard.html"])
        .current_dir(root)
        .output()
        .expect("run lint on sloppy-dashboard.html");
    assert_eq!(fail_out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&fail_out.stdout);
    assert!(stdout.contains("UI-11"));
    assert!(stdout.contains("UI-12"));
    assert!(stdout.contains("UI-14"));

    let pass_out = Command::new(bin)
        .args([
            "lint",
            "examples/fixed-dashboard.html",
            "examples/decision-page.html",
            "examples/monthly-report.html",
            "examples/hiring-dashboard.html",
            "examples/expense-guide.html",
            "examples/pitch-slides.html",
            "examples/deal-pricer.html",
            "examples/support-cheat-sheet.html",
        ])
        .current_dir(root)
        .output()
        .expect("run lint on all 8 clean HTML examples");
    assert_eq!(
        pass_out.status.code(),
        Some(0),
        "all 8 clean HTML examples should pass, got:\n{}",
        String::from_utf8_lossy(&pass_out.stdout)
    );
}

#[test]
fn social_and_regulated_profiles() {
    let bin = env!("CARGO_BIN_EXE_humancut");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let social_fail = Command::new(bin)
        .args(["lint", "--profile", "social", "examples/sloppy-social.md"])
        .current_dir(root)
        .output()
        .expect("run social lint fail");
    assert_eq!(social_fail.status.code(), Some(1));
    let s_out = String::from_utf8_lossy(&social_fail.stdout);
    assert!(s_out.contains("SO-01"));
    assert!(s_out.contains("SO-04"));

    let social_pass = Command::new(bin)
        .args(["lint", "--profile", "social", "examples/clean-social.md"])
        .current_dir(root)
        .output()
        .expect("run social lint pass");
    assert_eq!(social_pass.status.code(), Some(0));

    let reg_fail = Command::new(bin)
        .args([
            "lint",
            "--profile",
            "regulated",
            "examples/regulated-sloppy.html",
        ])
        .current_dir(root)
        .output()
        .expect("run regulated lint fail");
    assert_eq!(reg_fail.status.code(), Some(1));
    let r_out = String::from_utf8_lossy(&reg_fail.stdout);
    assert!(r_out.contains("UI-15"));
    assert!(r_out.contains("UI-16"));

    let reg_pass = Command::new(bin)
        .args([
            "lint",
            "--profile",
            "regulated",
            "examples/regulated-clean.html",
        ])
        .current_dir(root)
        .output()
        .expect("run regulated lint pass");
    assert_eq!(
        reg_pass.status.code(),
        Some(0),
        "regulated-clean.html should pass, got:\n{}",
        String::from_utf8_lossy(&reg_pass.stdout)
    );
}

#[test]
fn sarif_and_patterns_commands_work() {
    let catalog = load_embedded_catalog().unwrap();
    let findings = lint_content(
        "draft.md",
        "It's not just a tool; it's a revolution.\n",
        &catalog,
        &LintOptions {
            profile: Profile::Prose,
            ..LintOptions::default()
        },
    )
    .unwrap();
    let sarif = format_findings(&findings, OutputFormat::Sarif).unwrap();
    assert!(sarif.contains("\"version\": \"2.1.0\""));
    assert!(sarif.contains("ST-01"));

    let list = list_patterns(Some("ST"), None, None).unwrap();
    assert!(list.contains("ST-01"));
    let shown = show_pattern("ST-01").unwrap();
    assert!(shown.contains("Not X, but Y"));
}

#[test]
fn score_single_and_before_after_comparison() {
    let bin = env!("CARGO_BIN_EXE_humancut");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    // Before vs After prose
    let cmp_prose = Command::new(bin)
        .args([
            "score",
            "examples/sloppy-prose.md",
            "examples/clean-prose.md",
        ])
        .current_dir(root)
        .output()
        .expect("run score prose comparison");
    assert_eq!(cmp_prose.status.code(), Some(0));
    let out = String::from_utf8_lossy(&cmp_prose.stdout);
    assert!(out.contains("100/100"), "expected 100/100 in:\n{out}");
    assert!(
        out.contains("Resolved patterns:"),
        "expected Resolved patterns in:\n{out}"
    );

    // Before vs After HTML in markdown format
    let cmp_html = Command::new(bin)
        .args([
            "score",
            "examples/sloppy-dashboard.html",
            "examples/fixed-dashboard.html",
            "--format",
            "markdown",
        ])
        .current_dir(root)
        .output()
        .expect("run score html comparison");
    assert_eq!(cmp_html.status.code(), Some(0));
    let md_out = String::from_utf8_lossy(&cmp_html.stdout);
    assert!(md_out.contains("### Humancut Before vs After"));
    assert!(md_out.contains("| Score |"));

    // Single-file JSON score
    let single_json = Command::new(bin)
        .args(["score", "examples/sloppy-prose.md", "--format", "json"])
        .current_dir(root)
        .output()
        .expect("run score json");
    assert_eq!(single_json.status.code(), Some(0));
    let parsed: serde_json::Value =
        serde_json::from_slice(&single_json.stdout).expect("valid score JSON");
    assert!(parsed["score"].as_u64().unwrap() < 50);
    assert!(parsed["recommended_changes"].as_u64().unwrap() > 0);

    // --min-score gate
    let gate_fail = Command::new(bin)
        .args(["score", "examples/sloppy-prose.md", "--min-score", "90"])
        .current_dir(root)
        .output()
        .expect("run min-score fail");
    assert_eq!(gate_fail.status.code(), Some(1));

    let gate_pass = Command::new(bin)
        .args(["score", "examples/clean-prose.md", "--min-score", "90"])
        .current_dir(root)
        .output()
        .expect("run min-score pass");
    assert_eq!(gate_pass.status.code(), Some(0));
}
