//! Integration tests covering 0.18.0 CLI features: runtime inspector correlation
//! (`inspect --runtime`), state-preserving hot-reload compatibility (`dev --baseline`),
//! and staged temp-file writeback for multi-file formatting.
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

fn cargo_rsx() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cargo-rsx"))
}

fn run_stdin(args: &[&str], stdin: &str) -> std::process::Output {
    let mut child = cargo_rsx()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn line_col(source: &str, needle: &str) -> (u64, u64) {
    let offset = source.find(needle).expect("needle present");
    let prefix = &source[..offset];
    let line = prefix.matches('\n').count() as u64 + 1;
    let column = prefix.rsplit('\n').next().unwrap().chars().count() as u64 + 1;
    (line, column)
}

fn write_minimal_project(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    fs::create_dir_all(dir.join("src")).unwrap();
    let manifest = dir.join("Cargo.toml");
    fs::write(
        &manifest,
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"),
    )
    .unwrap();
    manifest
}

#[test]
fn inspect_runtime_correlates_live_snapshot_with_static_source() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"v018-inspect\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("src/main.rs"),
        r#"fn view() {
    rsx! {
        <button id="deploy-btn" class="px-12 py-8 bg-teal-700 bg-sky-700" onClick={h}>
            {"Deploy"}
        </button>
    };
}
fn main() {}
"#,
    )
    .unwrap();

    let snapshot_path = dir.path().join("snapshot.json");
    let snapshot = json!({
        "window": "DeployWorkbench",
        "viewport": [1080.0, 640.0],
        "selected_id": "deploy-btn",
        "elements": [
            {
                "id": "deploy-btn",
                "role": "button",
                "label": "Deploy",
                "bounds": { "x": 24.0, "y": 48.0, "width": 160.0, "height": 36.0 },
                "state": { "visible": true, "focused": true, "disabled": false, "selected": true },
                "computed_style": { "background": "#0369a1", "padding": "8px 12px" },
                "path": ["root", "deploy-btn"]
            },
            {
                "id": "dynamic-item-9",
                "bounds": { "x": 0.0, "y": 96.0, "width": 320.0, "height": 36.0 },
                "state": { "visible": true, "disabled": false },
                "computed_style": {},
                "path": ["dynamic-item-9"]
            }
        ]
    });
    fs::write(
        &snapshot_path,
        serde_json::to_string_pretty(&snapshot).unwrap(),
    )
    .unwrap();

    let manifest = dir.path().join("Cargo.toml");
    let json_out = cargo_rsx()
        .args([
            "inspect",
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--runtime",
            snapshot_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(json_out.status.success(), "{json_out:?}");
    let payload: Value = serde_json::from_slice(&json_out.stdout).unwrap();
    assert_eq!(payload["ok"], true);
    let elements = payload["report"]["elements"].as_array().unwrap();
    assert_eq!(elements.len(), 2);
    assert_eq!(elements[0]["id"], "deploy-btn");
    assert_eq!(elements[0]["selected"], true);
    assert_eq!(elements[0]["provenance"]["layout"], "runtime-observed");
    assert_eq!(elements[0]["provenance"]["state"], "runtime-observed");
    assert_eq!(
        elements[0]["provenance"]["computed_style"],
        "runtime-observed"
    );
    assert_eq!(
        elements[0]["provenance"]["source_mapping"],
        "static-inferred (matched by literal id)"
    );
    assert_eq!(
        elements[0]["static_inferred"]["inspection"]["tag"],
        "button"
    );
    assert!(elements[1]["static_inferred"].is_null());
    assert_eq!(
        elements[1]["provenance"]["source_mapping"],
        "runtime-only (no literal static id match)"
    );

    let text_out = cargo_rsx()
        .args([
            "inspect",
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--runtime",
            snapshot_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(text_out.status.success(), "{text_out:?}");
    let stdout = String::from_utf8_lossy(&text_out.stdout);
    assert!(stdout.contains("* #deploy-btn"), "{stdout}");
    assert!(stdout.contains("[runtime-observed] layout:"), "{stdout}");
    assert!(
        stdout.contains("[static-inferred (matched by literal id)] source:"),
        "{stdout}"
    );
    assert!(
        stdout.contains("[runtime-only (no literal static id match)] source: (unmatched)"),
        "{stdout}"
    );
}

#[test]
fn dev_baseline_detects_compatible_style_patch_and_incompatible_state_change() {
    let dir = tempfile::tempdir().unwrap();
    let before = dir.path().join("before.rs");
    let style_after = dir.path().join("style_after.rs");
    let schema_after = dir.path().join("schema_after.rs");

    fs::write(
        &before,
        "struct AppView { query: String, selected: usize }\nfn render() { rsx! { <div class=\"p-8\"/> }; }\n",
    )
    .unwrap();
    fs::write(
        &style_after,
        "struct AppView { query: String, selected: usize }\nfn render() { rsx! { <div class=\"p-16 bg-teal-700\"/> }; }\n",
    )
    .unwrap();
    fs::write(
        &schema_after,
        "struct AppView { query: String, selected: usize, pinned: bool }\nfn render() { rsx! { <div class=\"p-16\"/> }; }\n",
    )
    .unwrap();

    let ok_out = cargo_rsx()
        .args([
            "dev",
            style_after.to_str().unwrap(),
            "--baseline",
            before.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(ok_out.status.success(), "{ok_out:?}");
    let ok_json: Value = serde_json::from_slice(&ok_out.stdout).unwrap();
    assert_eq!(ok_json["ok"], true);
    assert_eq!(ok_json["compatibility"]["action"], "hot-patch");

    let restart_out = cargo_rsx()
        .args([
            "dev",
            schema_after.to_str().unwrap(),
            "--baseline",
            before.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(restart_out.status.code(), Some(1), "{restart_out:?}");
    let restart_json: Value = serde_json::from_slice(&restart_out.stdout).unwrap();
    assert_eq!(restart_json["ok"], false);
    assert_eq!(restart_json["compatibility"]["action"], "restart");
    assert_eq!(
        restart_json["compatibility"]["reasons"][0]["type_name"],
        "AppView"
    );
}

#[test]
fn fmt_write_stages_multiple_files_without_leaving_temp_files() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"v018-fmt\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("src/main.rs"),
        "mod other;\nfn main() { rsx! { <div class=\"p-4\"><span/></div> }; }\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("src/other.rs"),
        "pub fn view() { rsx! { <div class=\"gap-8\"><p/></div> }; }\n",
    )
    .unwrap();

    let out = cargo_rsx()
        .args([
            "fmt",
            "--manifest-path",
            dir.path().join("Cargo.toml").to_str().unwrap(),
            "--write",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let entries: Vec<_> = fs::read_dir(dir.path().join("src"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries.len(), 2, "unexpected leftover files: {entries:?}");
}

#[test]
fn inspect_runtime_reports_errors_and_minimal_snapshot_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = write_minimal_project(dir.path(), "v018-inspect-minimal");
    let source = "fn view() { rsx! { <div id=\"box\"/> }; }\nfn main() {}\n";
    fs::write(dir.path().join("src/main.rs"), source).unwrap();
    let manifest_str = manifest.to_str().unwrap();

    // Missing snapshot files and malformed JSON are reported as CLI errors.
    let missing = dir.path().join("missing.json");
    let out = cargo_rsx()
        .args(["inspect", "--runtime", missing.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("cannot read runtime snapshot"),
        "{out:?}"
    );

    let invalid = dir.path().join("invalid.json");
    fs::write(&invalid, "{ not json").unwrap();
    let out = cargo_rsx()
        .args([
            "inspect",
            "--manifest-path",
            manifest_str,
            "--runtime",
            invalid.to_str().unwrap(),
            "--offline",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("invalid runtime snapshot JSON"),
        "{out:?}"
    );

    // Required runtime fields (state.visible, bounds, id, elements) are enforced.
    let missing_state = dir.path().join("missing-state.json");
    fs::write(
        &missing_state,
        r#"{"elements":[{"id":"box","bounds":{"x":0,"y":0,"width":1,"height":1},"state":{}}]}"#,
    )
    .unwrap();
    let out = cargo_rsx()
        .args([
            "inspect",
            "--manifest-path",
            manifest_str,
            "--runtime",
            missing_state.to_str().unwrap(),
            "--offline",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("invalid runtime snapshot JSON"),
        "{out:?}"
    );

    // Optional window/viewport/selection/style fields may be omitted entirely.
    let snapshot = dir.path().join("minimal.json");
    fs::write(
        &snapshot,
        r#"{
            "elements": [{
                "id": "box",
                "bounds": { "x": 1.0, "y": 2.0, "width": 30.0, "height": 40.0 },
                "state": { "visible": true }
            }]
        }"#,
    )
    .unwrap();

    let json_out = cargo_rsx()
        .args([
            "inspect",
            "--manifest-path",
            manifest_str,
            "--runtime",
            snapshot.to_str().unwrap(),
            "--offline",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(json_out.status.success(), "{json_out:?}");
    let payload: Value = serde_json::from_slice(&json_out.stdout).unwrap();
    assert_eq!(payload["ok"], true);
    let report = &payload["report"];
    assert!(report.get("window").is_none());
    assert!(report.get("viewport").is_none());
    assert!(report.get("selected_id").is_none());
    let element = &report["elements"][0];
    assert_eq!(element["selected"], false);
    assert!(element["runtime"].get("role").is_none());
    assert!(element["runtime"].get("label").is_none());
    assert_eq!(element["runtime"]["computed_style"], json!({}));
    assert_eq!(element["runtime"]["path"], json!([]));
    assert_eq!(
        element["provenance"]["source_mapping"],
        "static-inferred (matched by literal id)"
    );
    let matched = &element["static_inferred"];
    assert_eq!(matched["inspection"]["tag"], "div");
    assert!(
        matched["file"].as_str().unwrap().ends_with("src/main.rs"),
        "{matched}"
    );
    let (line, column) = line_col(source, "div id=\"box\"");
    assert_eq!(matched["line"], line);
    assert_eq!(matched["column"], column);

    let text_out = cargo_rsx()
        .args([
            "inspect",
            "--manifest-path",
            manifest_str,
            "--runtime",
            snapshot.to_str().unwrap(),
            "--offline",
        ])
        .output()
        .unwrap();
    assert!(text_out.status.success(), "{text_out:?}");
    let stdout = String::from_utf8_lossy(&text_out.stdout);
    assert!(!stdout.contains("window:"), "{stdout}");
    assert!(!stdout.contains("viewport:"), "{stdout}");
    assert!(!stdout.contains("selected:"), "{stdout}");
    assert!(!stdout.contains("computed style:"), "{stdout}");
    assert!(stdout.contains("source:"), "{stdout}");
    assert!(
        !stdout.contains("runtime-only (no literal static id match)"),
        "{stdout}"
    );
}

#[test]
fn inspect_runtime_matches_multiple_files_duplicates_and_stdin() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = write_minimal_project(dir.path(), "v018-inspect-files");
    let manifest_str = manifest.to_str().unwrap();
    let source_a = "fn view() {\n    rsx! {\n        <div id=\"shared\"><button id=\"first-btn\" class=\"p-4\"/></div>\n    };\n}\n";
    let source_b = "fn other() {\n    rsx! {\n        <div>\n            <span id=\"shared\" class=\"p-4\"/>\n            <span id=\"second-only\" class=\"p-4\"/>\n        </div>\n    };\n}\n";
    fs::write(dir.path().join("src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(dir.path().join("src/a.rs"), source_a).unwrap();
    fs::write(dir.path().join("src/b.rs"), source_b).unwrap();

    let snapshot = dir.path().join("multi.json");
    fs::write(
        &snapshot,
        json!({
            "window": "MultiFile",
            "viewport": [800.0, 600.0],
            "selected_id": "not-in-snapshot",
            "elements": [
                { "id": "shared", "bounds": { "x": 0.0, "y": 0.0, "width": 10.0, "height": 10.0 }, "state": { "visible": true } },
                { "id": "first-btn", "bounds": { "x": 0.0, "y": 0.0, "width": 10.0, "height": 10.0 }, "state": { "visible": true } },
                { "id": "second-only", "bounds": { "x": 0.0, "y": 0.0, "width": 10.0, "height": 10.0 }, "state": { "visible": true } },
                { "id": "ghost", "bounds": { "x": 0.0, "y": 0.0, "width": 10.0, "height": 10.0 }, "state": { "visible": true } }
            ]
        })
        .to_string(),
    )
    .unwrap();

    let out = cargo_rsx()
        .args([
            "inspect",
            "--manifest-path",
            manifest_str,
            "--runtime",
            snapshot.to_str().unwrap(),
            "--offline",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let payload: Value = serde_json::from_slice(&out.stdout).unwrap();
    let elements = payload["report"]["elements"].as_array().unwrap();
    assert_eq!(elements.len(), 4);
    assert!(elements.iter().all(|el| el["selected"] == false));

    let shared = &elements[0]["static_inferred"];
    assert!(
        shared["file"].as_str().unwrap().ends_with("src/a.rs"),
        "{shared}"
    );
    assert_eq!(shared["inspection"]["tag"], "div");
    let (line, column) = line_col(source_a, "div id=\"shared\"");
    assert_eq!(shared["line"], line);
    assert_eq!(shared["column"], column);

    let first = &elements[1]["static_inferred"];
    assert!(first["file"].as_str().unwrap().ends_with("src/a.rs"));
    let (line, column) = line_col(source_a, "button id=\"first-btn\"");
    assert_eq!(first["line"], line);
    assert_eq!(first["column"], column);

    let second = &elements[2]["static_inferred"];
    assert!(
        second["file"].as_str().unwrap().ends_with("src/b.rs"),
        "{second}"
    );
    assert_eq!(second["inspection"]["tag"], "span");
    let (line, column) = line_col(source_b, "span id=\"second-only\"");
    assert_eq!(second["line"], line);
    assert_eq!(second["column"], column);

    assert!(elements[3]["static_inferred"].is_null());
    assert_eq!(
        elements[3]["provenance"]["source_mapping"],
        "runtime-only (no literal static id match)"
    );

    // Stdin sources are correlated with the same line/column reporting.
    let stdin_snapshot = dir.path().join("stdin.json");
    fs::write(
        &stdin_snapshot,
        json!({
            "elements": [
                { "id": "stdin-btn", "bounds": { "x": 0.0, "y": 0.0, "width": 10.0, "height": 10.0 }, "state": { "visible": true } }
            ]
        })
        .to_string(),
    )
    .unwrap();
    let stdin_source =
        "fn view() {\n    rsx! {\n        <button id=\"stdin-btn\" class=\"p-4\"/>\n    };\n}\n";
    let out = run_stdin(
        &[
            "inspect",
            "-",
            "--manifest-path",
            manifest_str,
            "--runtime",
            stdin_snapshot.to_str().unwrap(),
            "--offline",
            "--json",
        ],
        stdin_source,
    );
    assert!(out.status.success(), "{out:?}");
    let payload: Value = serde_json::from_slice(&out.stdout).unwrap();
    let matched = &payload["report"]["elements"][0]["static_inferred"];
    assert_eq!(matched["file"], "-");
    assert_eq!(matched["inspection"]["tag"], "button");
    let (line, column) = line_col(stdin_source, "button id=\"stdin-btn\"");
    assert_eq!(matched["line"], line);
    assert_eq!(matched["column"], column);
}

#[test]
fn dev_baseline_reports_text_errors_and_option_validation() {
    let dir = tempfile::tempdir().unwrap();
    let before = dir.path().join("before.rs");
    let style_after = dir.path().join("style_after.rs");
    let schema_after = dir.path().join("schema_after.rs");
    let invalid = dir.path().join("invalid.rs");

    fs::write(
        &before,
        "struct AppView { query: String, selected: usize }\nenum Mode { Idle, Busy(u32) }\nmod state { pub struct Inner { pub count: u32 } }\nstruct Boxed<T> { value: T }\n",
    )
    .unwrap();
    fs::write(
        &style_after,
        "struct AppView { query: String, selected: usize }\nenum Mode { Idle, Busy(u32) }\nmod state { pub struct Inner { pub count: u32 } }\nstruct Boxed<T> { value: T }\n",
    )
    .unwrap();
    fs::write(
        &schema_after,
        "struct AppView { query: String, selected: usize, pinned: bool }\nenum Mode { Idle, Busy(u32) }\nmod state { pub struct Inner { pub count: u32 } }\nstruct Boxed<T> { value: T }\n",
    )
    .unwrap();
    fs::write(&invalid, "struct Broken {").unwrap();

    let compatible = cargo_rsx()
        .args([
            "dev",
            style_after.to_str().unwrap(),
            "--baseline",
            before.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(compatible.status.success(), "{compatible:?}");
    let stdout = String::from_utf8_lossy(&compatible.stdout);
    assert!(
        stdout.contains("hot-reload state check [hot-patch]:"),
        "{stdout}"
    );
    assert!(
        stdout.contains("State layout is unchanged; safe to hot-patch"),
        "{stdout}"
    );

    let incompatible = cargo_rsx()
        .args([
            "dev",
            schema_after.to_str().unwrap(),
            "--baseline",
            before.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(incompatible.status.code(), Some(1), "{incompatible:?}");
    let stdout = String::from_utf8_lossy(&incompatible.stdout);
    assert!(
        stdout.contains("hot-reload state check [restart]:"),
        "{stdout}"
    );
    assert!(stdout.contains("  - AppView:"), "{stdout}");
    assert!(stdout.contains("falling back to full restart"), "{stdout}");

    // Enum reordering is incompatible and reports the enum type.
    let enum_after = dir.path().join("enum_after.rs");
    fs::write(
        &enum_after,
        "struct AppView { query: String, selected: usize }\nenum Mode { Busy(u32), Idle }\nmod state { pub struct Inner { pub count: u32 } }\nstruct Boxed<T> { value: T }\n",
    )
    .unwrap();
    let out = cargo_rsx()
        .args([
            "dev",
            enum_after.to_str().unwrap(),
            "--baseline",
            before.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let payload: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(payload["ok"], false);
    assert_eq!(payload["compatibility"]["action"], "restart");
    assert_eq!(payload["compatibility"]["reasons"][0]["type_name"], "Mode");
    assert!(
        payload["compatibility"]["reasons"][0]["detail"]
            .as_str()
            .unwrap()
            .contains("state layout changed")
    );

    // Nested module types are qualified in reasons.
    let nested_after = dir.path().join("nested_after.rs");
    fs::write(
        &nested_after,
        "struct AppView { query: String, selected: usize }\nenum Mode { Idle, Busy(u32) }\nmod state { pub struct Inner { pub count: u32, pub dirty: bool } }\nstruct Boxed<T> { value: T }\n",
    )
    .unwrap();
    let out = cargo_rsx()
        .args([
            "dev",
            nested_after.to_str().unwrap(),
            "--baseline",
            before.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let payload: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        payload["compatibility"]["reasons"][0]["type_name"],
        "state::Inner"
    );

    // Generic signature changes are incompatible.
    let generic_after = dir.path().join("generic_after.rs");
    fs::write(
        &generic_after,
        "struct AppView { query: String, selected: usize }\nenum Mode { Idle, Busy(u32) }\nmod state { pub struct Inner { pub count: u32 } }\nstruct Boxed<T, U> { value: T }\n",
    )
    .unwrap();
    let out = cargo_rsx()
        .args([
            "dev",
            generic_after.to_str().unwrap(),
            "--baseline",
            before.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let payload: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(
        payload["compatibility"]["reasons"][0]["detail"]
            .as_str()
            .unwrap()
            .contains("generics changed")
    );

    // Missing updated path and unreadable/invalid sources produce clear errors.
    let out = cargo_rsx()
        .args(["dev", "--baseline", before.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("requires an updated file path"),
        "{out:?}"
    );

    let out = cargo_rsx()
        .args([
            "dev",
            style_after.to_str().unwrap(),
            "--baseline",
            dir.path().join("missing-before.rs").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("cannot read baseline source"),
        "{out:?}"
    );

    let out = cargo_rsx()
        .args([
            "dev",
            dir.path().join("missing-after.rs").to_str().unwrap(),
            "--baseline",
            before.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("cannot read updated source"),
        "{out:?}"
    );

    let out = cargo_rsx()
        .args([
            "dev",
            style_after.to_str().unwrap(),
            "--baseline",
            invalid.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("invalid before source"),
        "{out:?}"
    );

    let out = cargo_rsx()
        .args([
            "dev",
            invalid.to_str().unwrap(),
            "--baseline",
            before.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("invalid after source"),
        "{out:?}"
    );

    // Help and option allowlists expose and validate the new flags.
    let help = cargo_rsx().args(["dev", "--help"]).output().unwrap();
    assert!(help.status.success(), "{help:?}");
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("--baseline"), "{stdout}");
    assert!(stdout.contains("Previous source revision"), "{stdout}");

    let help = cargo_rsx().args(["inspect", "--help"]).output().unwrap();
    assert!(help.status.success(), "{help:?}");
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("--runtime"), "{stdout}");
    assert!(stdout.contains("Runtime snapshot JSON"), "{stdout}");

    let out = cargo_rsx()
        .args([
            "dev",
            style_after.to_str().unwrap(),
            "--baseline",
            before.to_str().unwrap(),
            "--runtime",
            "snapshot.json",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("--runtime does not apply to `cargo rsx dev`"),
        "{out:?}"
    );

    let out = cargo_rsx()
        .args([
            "inspect",
            "--runtime",
            "snapshot.json",
            "--baseline",
            before.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("--baseline does not apply to `cargo rsx inspect`"),
        "{out:?}"
    );

    let out = cargo_rsx().args(["dev", "--baseline"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("--baseline requires a value"),
        "{out:?}"
    );
}

#[test]
fn fmt_and_migrate_write_stage_multiple_files_and_stay_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = write_minimal_project(dir.path(), "v018-stage-fmt");
    let manifest_str = manifest.to_str().unwrap();
    let main_path = dir.path().join("src/main.rs");
    let other_path = dir.path().join("src/other.rs");
    let main_source = "mod other;\nfn main() { rsx! { <div class=\"p-4\"><span/></div> }; }\n";
    let other_source = "pub fn view() { rsx! { <div class=\"gap-8\"><p/></div> }; }\n";
    fs::write(&main_path, main_source).unwrap();
    fs::write(&other_path, other_source).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&main_path, fs::Permissions::from_mode(0o750)).unwrap();
    }
    let permissions_before = fs::metadata(&main_path).unwrap().permissions();

    // --check reports changes without writing or staging files.
    let check = cargo_rsx()
        .args([
            "fmt",
            "--manifest-path",
            manifest_str,
            "--offline",
            "--check",
        ])
        .output()
        .unwrap();
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert!(
        String::from_utf8_lossy(&check.stderr).contains("would change"),
        "{check:?}"
    );
    assert_eq!(fs::read_to_string(&main_path).unwrap(), main_source);
    assert_eq!(fs::read_to_string(&other_path).unwrap(), other_source);

    let out = cargo_rsx()
        .args([
            "fmt",
            "--manifest-path",
            manifest_str,
            "--offline",
            "--write",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let formatted_main = fs::read_to_string(&main_path).unwrap();
    let formatted_other = fs::read_to_string(&other_path).unwrap();
    assert_ne!(formatted_main, main_source);
    assert_ne!(formatted_other, other_source);
    assert_eq!(
        fs::metadata(&main_path).unwrap().permissions(),
        permissions_before
    );
    let entries: Vec<_> = fs::read_dir(dir.path().join("src"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries.len(), 2, "unexpected leftover files: {entries:?}");

    // Re-running --write on already formatted files is a no-op.
    let out = cargo_rsx()
        .args([
            "fmt",
            "--manifest-path",
            manifest_str,
            "--offline",
            "--write",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(
        !String::from_utf8_lossy(&out.stderr).contains("updated "),
        "{out:?}"
    );
    assert_eq!(fs::read_to_string(&main_path).unwrap(), formatted_main);
    assert_eq!(fs::read_to_string(&other_path).unwrap(), formatted_other);

    // migrate --write also stages multiple files and leaves no temporary siblings.
    let migrate_dir = tempfile::tempdir().unwrap();
    let migrate_manifest = write_minimal_project(migrate_dir.path(), "v018-stage-migrate");
    let migrate_main = migrate_dir.path().join("src/main.rs");
    let migrate_other = migrate_dir.path().join("src/other.rs");
    fs::write(
        &migrate_main,
        "mod other;\nfn main() { rsx! { <div class=\"gap-4\"><span/></div> }; }\n",
    )
    .unwrap();
    fs::write(
        &migrate_other,
        "pub fn view() { rsx! { <div class=\"gap-8\"><p/></div> }; }\n",
    )
    .unwrap();
    let out = cargo_rsx()
        .args([
            "migrate",
            "--manifest-path",
            migrate_manifest.to_str().unwrap(),
            "--offline",
            "--write",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("After applying once"),
        "{out:?}"
    );
    assert!(
        fs::read_to_string(&migrate_main).unwrap().contains("gap-1"),
        "{}",
        fs::read_to_string(&migrate_main).unwrap()
    );
    assert!(
        fs::read_to_string(&migrate_other)
            .unwrap()
            .contains("gap-2"),
        "{}",
        fs::read_to_string(&migrate_other).unwrap()
    );
    let entries: Vec<_> = fs::read_dir(migrate_dir.path().join("src"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries.len(), 2, "unexpected leftover files: {entries:?}");
}

#[cfg(unix)]
#[test]
fn fmt_write_failure_on_read_only_file_leaves_earlier_files_untouched() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let manifest = write_minimal_project(dir.path(), "v018-stage-fail");
    let a_path = dir.path().join("src/a.rs");
    let b_path = dir.path().join("src/b.rs");
    let main_path = dir.path().join("src/main.rs");
    let a_source = "pub fn a() { rsx! { <div class=\"p-4\"><span/></div> }; }\n";
    let b_source = "pub fn b() { rsx! { <div class=\"gap-8\"><p/></div> }; }\n";
    fs::write(&a_path, a_source).unwrap();
    fs::write(&b_path, b_source).unwrap();
    fs::write(&main_path, "fn main() {}\n").unwrap();
    fs::set_permissions(&b_path, fs::Permissions::from_mode(0o444)).unwrap();

    let out = cargo_rsx()
        .args([
            "fmt",
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--offline",
            "--write",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("read-only"), "{stderr}");
    assert_eq!(fs::read_to_string(&a_path).unwrap(), a_source);
    assert_eq!(fs::read_to_string(&b_path).unwrap(), b_source);
    let entries: Vec<_> = fs::read_dir(dir.path().join("src"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries.len(), 3, "unexpected leftover files: {entries:?}");

    fs::set_permissions(&b_path, fs::Permissions::from_mode(0o644)).unwrap();
}
