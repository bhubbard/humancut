use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use humancut::build::load_embedded_catalog;
use humancut::lint::{format_findings, lint_content, LintOptions, OutputFormat, Profile};
use humancut::patterns_cmd::{list_patterns, show_pattern};
use humancut::validate::run_validate;

static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

fn make_temp_dir(label: &str) -> PathBuf {
    let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "humancut_cli_{label}_{}_{}",
        std::process::id(),
        id
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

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

#[test]
fn lint_and_score_piped_stdin() {
    let bin = env!("CARGO_BIN_EXE_humancut");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let mut lint_child = Command::new(bin)
        .args(["lint", "-"])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn lint -");
    lint_child
        .stdin
        .take()
        .unwrap()
        .write_all(b"It's not just a tool; it's a revolution.\n")
        .unwrap();
    let lint_out = lint_child.wait_with_output().unwrap();
    assert_eq!(lint_out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&lint_out.stdout);
    assert!(stdout.contains("ST-01"), "{stdout}");

    let mut score_child = Command::new(bin)
        .args(["score", "-", "--format", "json"])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn score -");
    score_child
        .stdin
        .take()
        .unwrap()
        .write_all(b"Two engineers shipped the cache patch in three days.\n")
        .unwrap();
    let score_out = score_child.wait_with_output().unwrap();
    assert_eq!(score_out.status.code(), Some(0));
    let parsed: serde_json::Value =
        serde_json::from_slice(&score_out.stdout).expect("valid stdin score JSON");
    assert_eq!(parsed["file"], "-");
    assert_eq!(parsed["score"], 100);
}

#[test]
fn lint_recursive_directory_and_fix_and_config_and_missing_file() {
    let bin = env!("CARGO_BIN_EXE_humancut");
    let dir = make_temp_dir("all");

    // 1. Recursive directory walk
    fs::create_dir_all(dir.join("nested")).unwrap();
    fs::create_dir_all(dir.join("node_modules")).unwrap();
    fs::write(dir.join("clean.md"), "Plain prose.\n").unwrap();
    fs::write(
        dir.join("nested/bad.md"),
        "It's not just a script; it's a platform.\n",
    )
    .unwrap();
    fs::write(
        dir.join("node_modules/ignored.md"),
        "Great question! Let's delve.\n",
    )
    .unwrap();

    let dir_out = Command::new(bin)
        .args(["lint", dir.to_str().unwrap()])
        .output()
        .expect("lint dir");
    assert_eq!(dir_out.status.code(), Some(1));
    let dir_stdout = String::from_utf8_lossy(&dir_out.stdout);
    assert!(dir_stdout.contains("ST-01"), "{dir_stdout}");
    assert!(!dir_stdout.contains("ignored.md"), "{dir_stdout}");

    // 2. --fix on temp file with U+202F, utm_source=chatgpt.com, and curly quotes
    let fix_file = dir.join("fixme.md");
    fs::write(
        &fix_file,
        "Revenue\u{202F}grew “fast” and “clean” at https://example.com?utm_source=chatgpt.com&ref=1.\n",
    )
    .unwrap();
    let fix_out = Command::new(bin)
        .args(["lint", "--fix", fix_file.to_str().unwrap()])
        .output()
        .expect("lint --fix");
    assert_eq!(
        fix_out.status.code(),
        Some(0),
        "after --fix, lint should pass; stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&fix_out.stdout),
        String::from_utf8_lossy(&fix_out.stderr)
    );
    let fixed_contents = fs::read_to_string(&fix_file).unwrap();
    assert_eq!(
        fixed_contents,
        "Revenue grew \"fast\" and \"clean\" at https://example.com?ref=1.\n"
    );

    // 3. --config suppressing ST-01 and auto-applying regulated profile
    let cfg_path = dir.join(".humancut.toml");
    fs::write(
        &cfg_path,
        "ignore_patterns = [\"ST-01\"]\nregulated_paths = [\"legal/\"]\n",
    )
    .unwrap();
    fs::create_dir_all(dir.join("legal")).unwrap();
    let legal_file = dir.join("legal/notice.html");
    fs::write(
        &legal_file,
        "<div class=\"meta\">Legal Notice</div><p>It's not just a rule; it's a law.</p>\n",
    )
    .unwrap();
    let cfg_out = Command::new(bin)
        .args([
            "lint",
            "--config",
            cfg_path.to_str().unwrap(),
            legal_file.to_str().unwrap(),
        ])
        .output()
        .expect("lint --config");
    assert_eq!(cfg_out.status.code(), Some(1));
    let cfg_stdout = String::from_utf8_lossy(&cfg_out.stdout);
    assert!(!cfg_stdout.contains("ST-01"), "{cfg_stdout}");
    assert!(cfg_stdout.contains("UI-15"), "{cfg_stdout}");

    // 4. Missing file returns exit code 2
    let missing_out = Command::new(bin)
        .args(["lint", dir.join("does_not_exist.md").to_str().unwrap()])
        .output()
        .expect("lint missing");
    assert_eq!(missing_out.status.code(), Some(2));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cli_build_validate_patterns_and_output_formats() {
    let bin = env!("CARGO_BIN_EXE_humancut");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    // humancut validate --check-sync
    let val_out = Command::new(bin)
        .args(["validate", "--check-sync"])
        .current_dir(root)
        .output()
        .expect("run validate --check-sync");
    assert_eq!(val_out.status.code(), Some(0));

    // humancut patterns list & show
    let pat_list = Command::new(bin)
        .args([
            "patterns",
            "list",
            "--category",
            "ST",
            "--strength",
            "strong",
            "--scope",
            "prose",
        ])
        .output()
        .expect("run patterns list");
    assert_eq!(pat_list.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&pat_list.stdout).contains("ST-01"));

    let pat_show = Command::new(bin)
        .args(["patterns", "show", "ST-01"])
        .output()
        .expect("run patterns show");
    assert_eq!(pat_show.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&pat_show.stdout).contains("Not X, but Y"));

    let pat_missing = Command::new(bin)
        .args(["patterns", "show", "ZZ-99"])
        .output()
        .expect("run patterns show missing");
    assert_eq!(pat_missing.status.code(), Some(2));

    // humancut lint --format json & sarif
    let lint_json = Command::new(bin)
        .args(["lint", "--format", "json", "examples/sloppy-prose.md"])
        .current_dir(root)
        .output()
        .expect("run lint --format json");
    assert_eq!(lint_json.status.code(), Some(1));
    assert!(serde_json::from_slice::<serde_json::Value>(&lint_json.stdout).is_ok());

    let lint_sarif = Command::new(bin)
        .args(["lint", "--format", "sarif", "examples/sloppy-prose.md"])
        .current_dir(root)
        .output()
        .expect("run lint --format sarif");
    assert_eq!(lint_sarif.status.code(), Some(1));
    let sarif: serde_json::Value = serde_json::from_slice(&lint_sarif.stdout).unwrap();
    assert_eq!(sarif["version"], "2.1.0");

    // humancut build --root <temp>
    let build_dir = make_temp_dir("cli_build");
    for sub in ["data", "templates"] {
        let src = root.join(sub);
        let dst = build_dir.join(sub);
        fs::create_dir_all(&dst).unwrap();
        for entry in fs::read_dir(src).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                fs::copy(entry.path(), dst.join(entry.file_name())).unwrap();
            }
        }
    }
    let build_out = Command::new(bin)
        .args(["build", "--root", build_dir.to_str().unwrap()])
        .output()
        .expect("run build --root");
    assert_eq!(build_out.status.code(), Some(0));
    assert!(build_dir.join("README.md").is_file());
    assert!(build_dir.join("skills/humancut/SKILL.md").is_file());

    let _ = fs::remove_dir_all(&build_dir);
}
