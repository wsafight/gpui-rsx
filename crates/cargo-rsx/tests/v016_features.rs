//! Integration tests covering 0.16.0 CLI features: inspect, perf, --diff, lint --fix/--dry-run,
//! optional --a11y checks, and theme references/unused/audit.
use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn cargo_rsx() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cargo-rsx"))
}

fn write_project(dir: &Path, rsx_toml: &str, main_rs: &str) {
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"v016-test\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    if !rsx_toml.is_empty() {
        fs::write(dir.join("rsx.toml"), rsx_toml).unwrap();
    }
    fs::write(dir.join("src/main.rs"), main_rs).unwrap();
}

#[test]
fn inspect_and_perf_report_static_facts_in_text_and_json() {
    let dir = tempfile::tempdir().unwrap();
    let main_rs = r#"
use gpui_rsx::rsx;
fn view(cls: &str, items: &[u32]) {
    let _ = rsx! {
        <button key={1} onClick={handler} class="p-4 p-8 bg-blue-500">{"Go"}</button>
    };
    let _ = rsx! {
        <div class={cls}>{for x in items { <div>{for y in items { <span /> }}</div> }}</div>
    };
}
"#;
    write_project(dir.path(), "", main_rs);
    let file = dir.path().join("src/main.rs");

    let inspect_out = cargo_rsx()
        .args(["inspect", file.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(inspect_out.status.success(), "{inspect_out:?}");
    let inspect_json: Value = serde_json::from_slice(&inspect_out.stdout).unwrap();
    assert_eq!(inspect_json["ok"], true);
    let el0 = &inspect_json["files"][0]["macros"][0]["elements"][0];
    assert_eq!(el0["tag"], "button");
    assert!(el0["id_status"].as_str().unwrap().contains("key"));
    assert_eq!(el0["styles"][1]["overrides"], "p-4");

    let perf_out = cargo_rsx()
        .args(["perf", file.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(perf_out.status.success(), "{perf_out:?}");
    let perf_json: Value = serde_json::from_slice(&perf_out.stdout).unwrap();
    assert_eq!(perf_json["measurement_kind"], "static-call-site-counts");
    assert_eq!(perf_json["total_dynamic_class_sites"], 1);
    assert_eq!(perf_json["total_nested_loop_collections"], 1);
}

#[test]
fn diff_preview_and_safe_lint_fix_are_idempotent_and_non_destructive_in_dry_run() {
    let dir = tempfile::tempdir().unwrap();
    let main_rs = "use gpui_rsx::rsx;\nfn view() { rsx! { <div class=\"flex-colum gap-8\"><span /></div> }; }\n";
    write_project(dir.path(), "", main_rs);
    let file = dir.path().join("src/main.rs");

    // fmt --diff does not modify disk
    let fmt_diff = cargo_rsx()
        .args(["fmt", file.to_str().unwrap(), "--diff"])
        .output()
        .unwrap();
    assert!(fmt_diff.status.success());
    let diff_text = String::from_utf8(fmt_diff.stdout).unwrap();
    assert!(diff_text.contains("--- a/") && diff_text.contains("+++ b/"));
    assert_eq!(fs::read_to_string(&file).unwrap(), main_rs);

    // migrate --diff does not modify disk
    let mig_diff = cargo_rsx()
        .args(["migrate", file.to_str().unwrap(), "--diff"])
        .output()
        .unwrap();
    assert!(mig_diff.status.success());
    assert!(
        String::from_utf8(mig_diff.stdout)
            .unwrap()
            .contains("gap-2")
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), main_rs);

    // lint --fix --dry-run previews without modifying disk
    let dry_run = cargo_rsx()
        .args(["lint", file.to_str().unwrap(), "--fix", "--dry-run"])
        .output()
        .unwrap();
    assert!(dry_run.status.success());
    assert!(
        String::from_utf8(dry_run.stdout)
            .unwrap()
            .contains("flex-col")
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), main_rs);

    // lint --fix applies safely and second run is idempotent
    let fix1 = cargo_rsx()
        .args(["lint", file.to_str().unwrap(), "--fix", "--json"])
        .output()
        .unwrap();
    assert!(fix1.status.success());
    let fix1_json: Value = serde_json::from_slice(&fix1.stdout).unwrap();
    assert_eq!(fix1_json["fixes"], 1);
    let after = fs::read_to_string(&file).unwrap();
    assert!(after.contains("flex-col"));

    let fix2 = cargo_rsx()
        .args(["lint", file.to_str().unwrap(), "--fix", "--json"])
        .output()
        .unwrap();
    assert!(fix2.status.success());
    let fix2_json: Value = serde_json::from_slice(&fix2.stdout).unwrap();
    assert_eq!(fix2_json["fixes"], 0);
    assert_eq!(fs::read_to_string(&file).unwrap(), after);
}

#[test]
fn theme_references_unused_audit_and_a11y_work_end_to_end() {
    let dir = tempfile::tempdir().unwrap();
    let rsx_toml = r##"
[colors]
brand = "#123456"
brand_dup = "#123456"
unused_accent = "#abcdef"

[spacing]
gutter = "16px"
pad = "16px"
"##;
    let main_rs = r##"
use gpui_rsx::rsx;
fn view() {
    let _ = rsx! {
        <button class="bg-brand text-[#ffffff] p-gutter"><svg src="x.svg" /></button>
    };
}
"##;
    write_project(dir.path(), rsx_toml, main_rs);
    let manifest = dir.path().join("Cargo.toml");
    let file = dir.path().join("src/main.rs");

    let refs = cargo_rsx()
        .args([
            "theme",
            "references",
            "brand",
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(refs.status.success(), "{refs:?}");
    let refs_json: Value = serde_json::from_slice(&refs.stdout).unwrap();
    assert_eq!(refs_json["count"], 1);

    let unused = cargo_rsx()
        .args([
            "theme",
            "unused",
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(unused.status.success(), "{unused:?}");
    let unused_json: Value = serde_json::from_slice(&unused.stdout).unwrap();
    assert!(
        unused_json["unused"]
            .as_array()
            .unwrap()
            .iter()
            .any(|u| u["name"] == "unused_accent")
    );

    let audit = cargo_rsx()
        .args([
            "theme",
            "audit",
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(audit.status.success(), "{audit:?}");
    let audit_json: Value = serde_json::from_slice(&audit.stdout).unwrap();
    assert_eq!(audit_json["duplicateColors"].as_array().unwrap().len(), 1);
    assert_eq!(audit_json["duplicateSpacing"].as_array().unwrap().len(), 1);
    assert_eq!(audit_json["hardcodedColors"].as_array().unwrap().len(), 1);

    // a11y is opt-in: default lint has no a11y warning, --a11y reports icon button name
    let plain_lint = cargo_rsx()
        .args(["lint", file.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    let plain_json: Value = serde_json::from_slice(&plain_lint.stdout).unwrap();
    assert!(
        !plain_json["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["diagnostic"]["code"] == "rsx/a11y-button-name")
    );

    let a11y_lint = cargo_rsx()
        .args(["lint", file.to_str().unwrap(), "--a11y", "--json"])
        .output()
        .unwrap();
    let a11y_json: Value = serde_json::from_slice(&a11y_lint.stdout).unwrap();
    assert!(
        a11y_json["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["diagnostic"]["code"] == "rsx/a11y-button-name")
    );
}

fn run_with_stdin(args: &[&str], input: &str) -> std::process::Output {
    let mut child = cargo_rsx()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Err(err) = child.stdin.take().unwrap().write_all(input.as_bytes()) {
        assert_eq!(err.kind(), std::io::ErrorKind::BrokenPipe, "{err}");
    }
    child.wait_with_output().unwrap()
}

#[test]
fn lint_fix_refuses_stdin_but_allows_dry_run_previews() {
    // Writing fixed output to stdin makes no sense and is rejected with an error.
    let out = run_with_stdin(
        &["lint", "-", "--fix"],
        "fn f(){rsx!{<div class=\"flex-colum\"/>};}",
    );
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("stdin"), "{stderr}");

    // A dry run is read-only, so stdin previews are fine and show the corrected class.
    let out = run_with_stdin(
        &["lint", "-", "--fix", "--dry-run"],
        "fn f(){rsx!{<div class=\"flex-colum\"/>};}",
    );
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("flex-col"), "{text}");
}

#[test]
fn inspect_and_perf_accept_rust_and_bare_rsx_on_stdin() {
    // Rust source on stdin: macros are discovered and reported.
    let rust = "fn view(cls: &str) { rsx! { <div class={cls} key={1} onClick={h} /> }; }";
    let out = run_with_stdin(&["inspect", "-"], rust);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("rsx!"), "{text}");
    assert!(text.contains("<div>"), "{text}");
    assert!(text.contains("gpui:"), "{text}");
    assert!(text.contains("class:"), "{text}");

    // A bare RSX body (starting with `<`) is inspected directly, not as Rust.
    let out = run_with_stdin(&["inspect", "-"], "<button onClick={h} class=\"p-4\" />");
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("<button>"), "{text}");
    assert!(text.contains("onClick"), "{text}");

    // perf counts the dynamic class site from stdin too.
    let out = run_with_stdin(&["perf", "-"], rust);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("static-call-site-counts"), "{text}");
    assert!(text.contains("Dynamic class sites: 1"), "{text}");
}

#[test]
fn inspect_and_perf_text_output_cover_recommendations_and_parse_errors() {
    let dir = tempfile::tempdir().unwrap();
    let main_rs = r#"
use gpui_rsx::rsx;
fn view(cls: &str) {
    let _ = rsx! { <div class={cls}>{for x in xs { <div>{for y in ys { <span /> }}</div> }}</div> };
    let _ = rsx! { <div class={cls} /> };
}
"#;
    write_project(dir.path(), "", main_rs);
    let file = dir.path().join("src/main.rs");

    // Text output includes the aggregate line, per-file details and recommendations.
    let perf_out = cargo_rsx()
        .args(["perf", file.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(perf_out.status.success(), "{perf_out:?}");
    let text = String::from_utf8(perf_out.stdout).unwrap();
    assert!(text.contains("nested: 1"), "{text}");
    assert!(text.contains("Recommendation:"), "{text}");
    assert!(text.contains("rsx_runtime"), "{text}");
    assert!(text.contains("main.rs"), "{text}");

    // inspect reports parse errors in the exit code instead of silently succeeding.
    fs::write(&file, "fn view() { rsx! { <div class= }; }").unwrap();
    let inspect_out = cargo_rsx()
        .args(["inspect", file.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(
        !inspect_out.status.success(),
        "parse errors must fail the command"
    );
    let json: Value = serde_json::from_slice(&inspect_out.stdout).unwrap();
    assert_eq!(json["ok"], false);
    assert!(json["files"][0]["macros"][0]["parseError"].is_string());

    let inspect_text = cargo_rsx()
        .args(["inspect", file.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!inspect_text.status.success());
    assert!(
        String::from_utf8(inspect_text.stdout)
            .unwrap()
            .contains("parse error")
    );
}
