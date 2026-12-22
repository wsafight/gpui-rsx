//! Integration tests covering 0.17.0 CLI features: refactor (references, rename-component,
//! rename-prop, rename-token), perf --check/--baseline, stories --check, and visual compare/approve.
use gpui_rsx_tools::visual::RgbaImage;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;

fn cargo_rsx() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cargo-rsx"))
}

fn write_workspace(dir: &Path) {
    fs::create_dir_all(dir.join("src/components")).unwrap();
    fs::create_dir_all(dir.join("src/bin")).unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"v017-test\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(dir.join("rsx.toml"), "[colors]\nbrand = \"#123456\"\n").unwrap();
    fs::write(
        dir.join("src/components/user_card.rs"),
        "#[component]\npub struct UserCard { pub user_name: String }\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/components/mod.rs"),
        "pub mod user_card;\npub use user_card::UserCard;\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/main.rs"),
        concat!(
            "mod components;\n",
            "use crate::components::user_card::UserCard as ProfileCard;\n",
            "fn view() { rsx! { <ProfileCard userName={\"Ada\"} class=\"bg-brand hover:text-brand\" /> }; }\n",
            "fn main() {}\n",
        ),
    )
    .unwrap();
    fs::write(dir.join("src/bin/stories.rs"), "fn main() {}\n").unwrap();
}

#[test]
fn refactor_references_and_safe_renames_preview_and_apply() {
    let dir = tempfile::tempdir().unwrap();
    write_workspace(dir.path());
    let manifest = dir.path().join("Cargo.toml");
    let manifest_str = manifest.to_str().unwrap();

    // 1. Find references to UserCard.
    let refs = cargo_rsx()
        .args([
            "refactor",
            "references",
            "UserCard",
            "--manifest-path",
            manifest_str,
            "--json",
        ])
        .output()
        .unwrap();
    assert!(refs.status.success(), "{refs:?}");
    let refs_json: Value = serde_json::from_slice(&refs.stdout).unwrap();
    assert!(refs_json["references"].as_array().unwrap().len() >= 3);

    // 2. Dry-run rename-token brand -> accent does not touch disk.
    let preview = cargo_rsx()
        .args([
            "refactor",
            "rename-token",
            "brand",
            "accent",
            "--manifest-path",
            manifest_str,
            "--json",
        ])
        .output()
        .unwrap();
    assert!(preview.status.success(), "{preview:?}");
    let preview_json: Value = serde_json::from_slice(&preview.stdout).unwrap();
    assert_eq!(preview_json["written"], false);
    assert!(
        fs::read_to_string(dir.path().join("rsx.toml"))
            .unwrap()
            .contains("brand")
    );

    // 3. Apply rename-token and rename-prop and rename-component.
    let apply_tok = cargo_rsx()
        .args([
            "refactor",
            "rename-token",
            "brand",
            "accent",
            "--manifest-path",
            manifest_str,
            "--write",
        ])
        .output()
        .unwrap();
    assert!(apply_tok.status.success(), "{apply_tok:?}");
    assert!(
        fs::read_to_string(dir.path().join("rsx.toml"))
            .unwrap()
            .contains("accent = \"#123456\"")
    );
    assert!(
        fs::read_to_string(dir.path().join("src/main.rs"))
            .unwrap()
            .contains("bg-accent hover:text-accent")
    );

    let apply_prop = cargo_rsx()
        .args([
            "refactor",
            "rename-prop",
            "UserCard",
            "user_name",
            "display_name",
            "--manifest-path",
            manifest_str,
            "--write",
        ])
        .output()
        .unwrap();
    assert!(apply_prop.status.success(), "{apply_prop:?}");
    assert!(
        fs::read_to_string(dir.path().join("src/main.rs"))
            .unwrap()
            .contains("displayName={\"Ada\"}")
    );

    let apply_comp = cargo_rsx()
        .args([
            "refactor",
            "rename-component",
            "UserCard",
            "MemberCard",
            "--manifest-path",
            manifest_str,
            "--write",
        ])
        .output()
        .unwrap();
    assert!(apply_comp.status.success(), "{apply_comp:?}");
    assert!(
        fs::read_to_string(dir.path().join("src/components/user_card.rs"))
            .unwrap()
            .contains("pub struct MemberCard")
    );
    assert!(
        fs::read_to_string(dir.path().join("src/components/mod.rs"))
            .unwrap()
            .contains("pub use user_card::MemberCard;")
    );
    let main_after = fs::read_to_string(dir.path().join("src/main.rs")).unwrap();
    assert!(main_after.contains("MemberCard as ProfileCard"));
    assert!(main_after.contains("<ProfileCard"));
}

#[test]
fn perf_check_and_stories_check_enforce_budgets_and_targets() {
    let dir = tempfile::tempdir().unwrap();
    write_workspace(dir.path());
    let manifest = dir.path().join("Cargo.toml");
    let manifest_str = manifest.to_str().unwrap();

    // Clean workspace passes default perf --check.
    let clean = cargo_rsx()
        .args(["perf", "--manifest-path", manifest_str, "--check", "--json"])
        .output()
        .unwrap();
    assert!(clean.status.success(), "{clean:?}");
    let clean_json: Value = serde_json::from_slice(&clean.stdout).unwrap();
    assert_eq!(clean_json["ok"], true);

    // Save baseline report, then introduce a nested loop regression.
    let baseline_path = dir.path().join("perf-baseline.json");
    fs::write(
        &baseline_path,
        serde_json::to_string_pretty(&clean_json["report"]).unwrap(),
    )
    .unwrap();
    fs::write(
        dir.path().join("src/main.rs"),
        "fn view(c: &str) { rsx! { <div class={c}>{for x in xs { <div>{for y in ys { <span/> }}</div> }}</div> }; }\nfn main() {}\n",
    )
    .unwrap();
    let regressed = cargo_rsx()
        .args([
            "perf",
            "--manifest-path",
            manifest_str,
            "--check",
            "--baseline",
            baseline_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!regressed.status.success());
    let reg_json: Value = serde_json::from_slice(&regressed.stdout).unwrap();
    assert_eq!(reg_json["ok"], false);
    assert!(!reg_json["violations"].as_array().unwrap().is_empty());

    // stories --check detects src/bin/stories.rs.
    let stories = cargo_rsx()
        .args([
            "stories",
            "--manifest-path",
            manifest_str,
            "--check",
            "--theme",
            "light",
            "--state",
            "loading",
            "--width",
            "420",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(stories.status.success(), "{stories:?}");
    let stories_json: Value = serde_json::from_slice(&stories.stdout).unwrap();
    assert_eq!(stories_json["ok"], true);
    assert_eq!(stories_json["bin"], "stories");
    assert_eq!(stories_json["env"]["RSX_STORY_THEME"], "light");
    assert_eq!(stories_json["env"]["RSX_STORY_STATE"], "loading");
    assert_eq!(stories_json["env"]["RSX_STORY_WIDTH"], "420");
}

#[test]
fn visual_compare_and_approve_manage_baselines_and_png_diffs() {
    let dir = tempfile::tempdir().unwrap();
    let baseline_path = dir.path().join("baselines/card-dark.ppm");
    let actual_path = dir.path().join("actual/card-dark.ppm");
    let diff_path = dir.path().join("diffs/card-dark.png");
    fs::create_dir_all(actual_path.parent().unwrap()).unwrap();

    let img_v1 = RgbaImage::solid(8, 8, [0x12, 0x34, 0x56, 0xff]);
    fs::write(&actual_path, img_v1.encode_ppm()).unwrap();

    // Approve v1 as baseline.
    let approve = cargo_rsx()
        .args([
            "visual",
            "approve",
            actual_path.to_str().unwrap(),
            baseline_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(approve.status.success(), "{approve:?}");
    assert!(baseline_path.exists());
    assert!(baseline_path.with_extension("spec.json").exists());

    // Identical image matches.
    let ok_cmp = cargo_rsx()
        .args([
            "visual",
            "compare",
            baseline_path.to_str().unwrap(),
            actual_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(ok_cmp.status.success(), "{ok_cmp:?}");

    // Mutate pixel color -> regression detected and PNG diff written.
    let mut img_v2 = img_v1;
    img_v2.data[0] = 0xff;
    fs::write(&actual_path, img_v2.encode_ppm()).unwrap();
    let fail_cmp = cargo_rsx()
        .args([
            "visual",
            "compare",
            baseline_path.to_str().unwrap(),
            actual_path.to_str().unwrap(),
            "--diff-output",
            diff_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!fail_cmp.status.success());
    let fail_json: Value = serde_json::from_slice(&fail_cmp.stdout).unwrap();
    assert_eq!(fail_json["ok"], false);
    assert_eq!(fail_json["report"]["diff_pixels"], 1);
    let png = fs::read(&diff_path).unwrap();
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));

    // Tolerance allows small channel deltas without failing.
    let mut img_v3 = RgbaImage::solid(8, 8, [0x12, 0x34, 0x56, 0xff]);
    img_v3.data[0] = 0x15;
    fs::write(&actual_path, img_v3.encode_ppm()).unwrap();
    let tol_ok = cargo_rsx()
        .args([
            "visual",
            "compare",
            baseline_path.to_str().unwrap(),
            actual_path.to_str().unwrap(),
            "--tolerance",
            "4",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(tol_ok.status.success(), "{tol_ok:?}");

    // Custom spec JSON and PPM diff output are supported.
    let spec_path = dir.path().join("spec.json");
    fs::write(
        &spec_path,
        r#"{"platform":"macos-aarch64","font":"SF Pro","scale_factor":2.0,"width":420,"height":320,"theme":"light","state":"loading"}"#,
    )
    .unwrap();
    let ppm_diff = dir.path().join("diffs/card-light.ppm");
    let spec_cmp = cargo_rsx()
        .args([
            "visual",
            "compare",
            baseline_path.to_str().unwrap(),
            actual_path.to_str().unwrap(),
            "--spec",
            spec_path.to_str().unwrap(),
            "--diff-output",
            ppm_diff.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!spec_cmp.status.success());
    let spec_json: Value = serde_json::from_slice(&spec_cmp.stdout).unwrap();
    assert_eq!(spec_json["spec"]["theme"], "light");
    assert_eq!(spec_json["spec"]["state"], "loading");
    assert!(fs::read(&ppm_diff).unwrap().starts_with(b"P6\n"));
}

#[test]
fn refactor_ambiguity_stories_missing_bin_and_perf_budget_json_behave_safely() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("src/a")).unwrap();
    fs::create_dir_all(dir.path().join("src/b")).unwrap();
    fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"v017-edge\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    let badge = "#[component]\npub struct Badge { pub label: String }\n";
    fs::write(dir.path().join("src/a/badge.rs"), badge).unwrap();
    fs::write(dir.path().join("src/b/badge.rs"), badge).unwrap();
    fs::write(
        dir.path().join("src/main.rs"),
        "fn view(c: &str) { rsx! { <div class={c} /> }; }\nfn main() {}\n",
    )
    .unwrap();
    let manifest = dir.path().join("Cargo.toml");
    let manifest_str = manifest.to_str().unwrap();

    // 1. Ambiguous component rename fails and leaves files untouched.
    let ambig = cargo_rsx()
        .args([
            "refactor",
            "rename-component",
            "Badge",
            "Pill",
            "--manifest-path",
            manifest_str,
            "--write",
        ])
        .output()
        .unwrap();
    assert!(!ambig.status.success());
    assert!(String::from_utf8_lossy(&ambig.stderr).contains("ambiguous"));
    assert_eq!(
        fs::read_to_string(dir.path().join("src/a/badge.rs")).unwrap(),
        badge
    );

    // 2. stories --check fails cleanly when no stories binary exists.
    let no_stories = cargo_rsx()
        .args([
            "stories",
            "--manifest-path",
            manifest_str,
            "--check",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!no_stories.status.success());
    let no_stories_json: Value = serde_json::from_slice(&no_stories.stdout).unwrap();
    assert_eq!(no_stories_json["ok"], false);

    // 3. perf --check accepts a standalone PerfBudget JSON file.
    let budget_path = dir.path().join("budget.json");
    fs::write(&budget_path, r#"{"max_dynamic_class_sites":0}"#).unwrap();
    let budget_fail = cargo_rsx()
        .args([
            "perf",
            "--manifest-path",
            manifest_str,
            "--check",
            "--baseline",
            budget_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!budget_fail.status.success());
    let budget_json: Value = serde_json::from_slice(&budget_fail.stdout).unwrap();
    assert_eq!(budget_json["ok"], false);
    assert!(
        budget_json["violations"][0]
            .as_str()
            .unwrap()
            .contains("dynamic class")
    );

    // 4. Help output works for new 0.17.0 subcommands.
    for cmd in ["refactor", "stories", "visual"] {
        let help = cargo_rsx().args([cmd, "--help"]).output().unwrap();
        assert!(help.status.success(), "{cmd} --help failed: {help:?}");
    }
}
