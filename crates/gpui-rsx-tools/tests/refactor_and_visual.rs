//! Integration tests for 0.17.0 tooling: workspace refactoring, theme token rename,
//! visual regression comparison/encoding, and performance budget checks.
use gpui_rsx_core::{ClassMode, Theme};
use gpui_rsx_tools::components::ComponentIndex;
use gpui_rsx_tools::perf::{PerfBudget, analyze_file, summarize};
use gpui_rsx_tools::refactor::{
    ReferenceKind, TextEdit, apply_edits, find_component_references, rename_component, rename_prop,
    rename_theme_token, suggest_component_import,
};
use gpui_rsx_tools::visual::{RgbaImage, VisualSpec, compare_images};
use std::path::{Path, PathBuf};

#[test]
fn apply_edits_sorts_unordered_edits_and_rejects_overlap_or_oob() {
    let src = "abcdef";
    let applied = apply_edits(
        src,
        &[
            TextEdit {
                start: 4,
                end: 6,
                replacement: "EF".into(),
            },
            TextEdit {
                start: 0,
                end: 2,
                replacement: "AB".into(),
            },
        ],
    )
    .unwrap();
    assert_eq!(applied, "ABcdEF");

    // Overlapping edits fail cleanly.
    let overlap = apply_edits(
        src,
        &[
            TextEdit {
                start: 0,
                end: 3,
                replacement: "X".into(),
            },
            TextEdit {
                start: 2,
                end: 4,
                replacement: "Y".into(),
            },
        ],
    );
    assert!(overlap.is_err());

    // Out-of-bounds edit fails cleanly.
    let oob = apply_edits(
        src,
        &[TextEdit {
            start: 4,
            end: 10,
            replacement: "Z".into(),
        }],
    );
    assert!(oob.is_err());
}

#[test]
fn rename_component_handles_qualified_tags_fn_components_and_validation() {
    let card_path = PathBuf::from("src/ui/badge.rs");
    let view_path = PathBuf::from("src/view.rs");
    let card_src = concat!(
        "#[component]\n",
        "pub fn StatusBadge(label: String) -> impl IntoElement { div() }\n",
        "#[component]\n",
        "pub struct Existing { pub id: u32 }\n",
    )
    .to_owned();
    let view_src = concat!(
        "use crate::ui::badge::StatusBadge;\n",
        "fn render() {\n",
        "    rsx! { <div><StatusBadge label={\"ok\"} /><ui::badge::StatusBadge label={\"ok\"} /></div> };\n",
        "}\n",
    )
    .to_owned();
    let mut index = ComponentIndex::new();
    index.update_file(&card_path, &card_src);
    let files = vec![
        (card_path.clone(), card_src.clone()),
        (view_path.clone(), view_src.clone()),
    ];

    // Invalid identifier is rejected.
    assert!(rename_component(&index, &files, &card_path, "StatusBadge", "123Bad").is_err());
    assert!(rename_component(&index, &files, &card_path, "StatusBadge", "").is_err());
    // Colliding with an existing component in the same file is rejected.
    assert!(rename_component(&index, &files, &card_path, "StatusBadge", "Existing").is_err());
    // Renaming to the same name produces an empty plan.
    let noop = rename_component(&index, &files, &card_path, "StatusBadge", "StatusBadge").unwrap();
    assert!(noop.edits.is_empty());

    // Valid rename updates fn definition, import, bare usage, and qualified usage.
    let refs = find_component_references(&index, &files, &card_path, "StatusBadge").unwrap();
    assert!(refs.iter().any(|r| r.kind == ReferenceKind::Definition));
    assert!(refs.iter().any(|r| r.kind == ReferenceKind::Import));
    assert_eq!(
        refs.iter()
            .filter(|r| r.kind == ReferenceKind::Usage)
            .count(),
        2
    );

    let plan = rename_component(&index, &files, &card_path, "StatusBadge", "AlertPill").unwrap();
    let new_card = plan.apply_to(&card_path, &card_src).unwrap();
    assert!(new_card.contains("pub fn AlertPill(label: String)"));
    let new_view = plan.apply_to(&view_path, &view_src).unwrap();
    assert!(new_view.contains("use crate::ui::badge::AlertPill;"));
    assert!(new_view.contains("<AlertPill label="));
    assert!(new_view.contains("<ui::badge::AlertPill label="));
}

#[test]
fn rename_prop_handles_fn_components_flag_if_and_error_guards() {
    let comp_path = PathBuf::from("src/ui/toggle.rs");
    let view_path = PathBuf::from("src/view.rs");
    let comp_src = concat!(
        "#[component]\n",
        "pub fn Toggle(#[prop(default)] is_active: bool, label: String) -> impl IntoElement { div() }\n",
    )
    .to_owned();
    let view_src = concat!(
        "use crate::ui::toggle::Toggle;\n",
        "fn render(flag: bool) {\n",
        "    rsx! { <div><Toggle is_active label={\"a\"} /><Toggle isActive={flag} label={\"b\"} /><Toggle is_active_if={flag} label={\"c\"} /></div> };\n",
        "}\n",
    )
    .to_owned();
    let mut index = ComponentIndex::new();
    index.update_file(&comp_path, &comp_src);
    let files = vec![
        (comp_path.clone(), comp_src.clone()),
        (view_path.clone(), view_src.clone()),
    ];

    // Missing old prop or colliding new prop fails.
    assert!(rename_prop(&index, &files, &comp_path, "Toggle", "missing", "next").is_err());
    assert!(rename_prop(&index, &files, &comp_path, "Toggle", "is_active", "label").is_err());
    assert!(
        rename_prop(
            &index,
            &files,
            &comp_path,
            "Toggle",
            "is_active",
            "bad-name"
        )
        .is_err()
    );

    let plan = rename_prop(
        &index,
        &files,
        &comp_path,
        "Toggle",
        "is_active",
        "is_enabled",
    )
    .unwrap();
    assert!(
        plan.apply_to(&comp_path, &comp_src)
            .unwrap()
            .contains("is_enabled: bool")
    );
    let new_view = plan.apply_to(&view_path, &view_src).unwrap();
    assert!(new_view.contains("<Toggle is_enabled label="));
    assert!(new_view.contains("<Toggle isEnabled={flag}"));
    assert!(new_view.contains("<Toggle is_enabled_if={flag}"));
}

#[test]
fn suggest_component_import_skips_visible_qualified_and_ambiguous_tags() {
    let card_a = PathBuf::from("src/a/card.rs");
    let card_b = PathBuf::from("src/b/card.rs");
    let pill_path = PathBuf::from("src/ui/pill.rs");
    let view_path = PathBuf::from("src/view.rs");
    let mut index = ComponentIndex::new();
    index.update_file(&card_a, "#[component] pub struct Card { title: String }");
    index.update_file(&card_b, "#[component] pub struct Card { title: String }");
    index.update_file(&pill_path, "#[component] pub struct Pill { text: String }");

    // Ambiguous `Card` produces no auto-import.
    assert!(suggest_component_import(&index, &view_path, "fn f() {}", "Card").is_none());
    // Qualified path produces no auto-import.
    assert!(suggest_component_import(&index, &view_path, "fn f() {}", "ui::Pill").is_none());
    // Same file definition produces no auto-import.
    assert!(suggest_component_import(&index, &pill_path, "fn f() {}", "Pill").is_none());
    // Already imported produces no auto-import.
    let already = "use crate::ui::pill::Pill;\nfn f() {}";
    assert!(suggest_component_import(&index, &view_path, already, "Pill").is_none());
    // File without existing `use` inserts at byte 0.
    let (path, edit) = suggest_component_import(&index, &view_path, "fn f() {}", "Pill").unwrap();
    assert_eq!(path, "crate::ui::pill::Pill");
    assert_eq!(edit.start, 0);
    assert_eq!(
        apply_edits("fn f() {}", &[edit]).unwrap(),
        "use crate::ui::pill::Pill;\nfn f() {}"
    );
}

#[test]
fn rename_theme_token_warns_on_dynamic_class_and_rejects_ambiguous_or_colliding_tokens() {
    let toml_path = PathBuf::from("rsx.toml");
    let view_path = PathBuf::from("src/view.rs");
    let toml_src = concat!(
        "[colors]\n",
        "brand = \"#123456\"\n",
        "brand-soft = \"#654321\"\n",
        "accent = \"#abcdef\"\n",
        "[spacing]\n",
        "dup = \"8px\"\n",
        "[radius]\n",
        "dup = \"4px\"\n",
    )
    .to_owned();
    let theme = Theme::parse(&toml_src).unwrap();
    let view_src = concat!(
        "fn f(dyn_cls: &str, ok: bool) {\n",
        "    rsx! {\n",
        "        <div\n",
        "            class=\"bg-brand bg-brand-soft hover:focus:border-brand\"\n",
        "            whenClass={(ok, \"text-brand\")}\n",
        "            hoverClass=\"bg-brand\"\n",
        "        >\n",
        "            <span class={dyn_cls} />\n",
        "        </div>\n",
        "    };\n",
        "}\n",
    )
    .to_owned();
    let files = vec![(view_path.clone(), view_src.clone())];

    // Guard rails: invalid name, missing token, multi-section ambiguity, existing target.
    assert!(
        rename_theme_token(&theme, &toml_path, &toml_src, &files, "brand", "bad name!").is_err()
    );
    assert!(rename_theme_token(&theme, &toml_path, &toml_src, &files, "missing", "next").is_err());
    assert!(rename_theme_token(&theme, &toml_path, &toml_src, &files, "dup", "next").is_err());
    assert!(rename_theme_token(&theme, &toml_path, &toml_src, &files, "brand", "accent").is_err());

    let plan =
        rename_theme_token(&theme, &toml_path, &toml_src, &files, "brand", "primary").unwrap();
    assert_eq!(plan.warnings.len(), 1);
    assert!(plan.warnings[0].contains("dynamic class"));
    let new_toml = plan.apply_to(&toml_path, &toml_src).unwrap();
    assert!(new_toml.contains("primary = \"#123456\""));
    assert!(new_toml.contains("brand-soft = \"#654321\""));
    let new_view = plan.apply_to(&view_path, &view_src).unwrap();
    assert!(new_view.contains("bg-primary bg-brand-soft hover:focus:border-primary"));
    assert!(new_view.contains("whenClass={(ok, \"text-primary\")}"));
    assert!(new_view.contains("hoverClass=\"bg-primary\""));
}

#[test]
fn visual_ppm_parser_rejects_malformed_inputs_and_supports_comments() {
    // Buffer length mismatch.
    assert!(RgbaImage::new(2, 2, vec![0; 12]).is_err());
    // Unsupported format via read_file.
    let dir = std::env::temp_dir().join(format!("rsx-visual-err-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bad_file = dir.join("not-ppm.png");
    std::fs::write(&bad_file, b"\x89PNG\r\n\x1a\n").unwrap();
    assert!(RgbaImage::read_file(&bad_file).is_err());
    let _ = std::fs::remove_dir_all(&dir);

    // Malformed PPM headers / payloads.
    assert!(RgbaImage::decode_ppm(b"P3\n1 1\n255\n0 0 0").is_err());
    assert!(RgbaImage::decode_ppm(b"P6\n1 1\n65535\n\x00\x00\x00").is_err());
    assert!(RgbaImage::decode_ppm(b"P6\n2 2\n255\n\x00\x00").is_err());

    // Valid PPM with comment lines.
    let mut ppm = b"P6\n# comment line\n1 1\n# another\n255\n".to_vec();
    ppm.extend_from_slice(&[10, 20, 30]);
    let img = RgbaImage::decode_ppm(&ppm).unwrap();
    assert_eq!(img.width, 1);
    assert_eq!(img.height, 1);
    assert_eq!(img.data, vec![10, 20, 30, 255]);

    // Unchanged pixels render dimmed grayscale in the diff image.
    let (report, diff) = compare_images(&img, &img, 0);
    assert!(report.matched);
    assert_eq!(report.diff_ratio, 0.0);
    assert_eq!(diff.data[0], diff.data[1]);
    assert_eq!(diff.data[1], diff.data[2]);
    assert_eq!(diff.data[3], 255);

    let spec = VisualSpec::default();
    assert!(!spec.platform.is_empty());
    assert_eq!(
        Path::new("a.ppm").with_extension("spec.json"),
        Path::new("a.spec.json")
    );
}

#[test]
fn perf_budget_checks_every_metric_boundary() {
    let src = concat!(
        "fn a(c: &str) { rsx! { <div class={c}>{for x in xs { <div>{for y in ys { <span/> }}</div> }}</div> }; }\n",
        "fn b(c: &str) { rsx! { <div class={c} /> }; }\n",
    );
    let report = summarize(vec![analyze_file(
        "src/main.rs",
        src,
        ClassMode::PERMISSIVE,
    )]);
    // Exact boundary passes.
    let exact = PerfBudget {
        max_dynamic_class_sites: Some(2),
        max_inline_runtime_helpers: Some(2),
        max_nested_loop_collections: Some(1),
        max_macro_calls: Some(2),
    };
    assert!(report.check_budget(&exact).ok);

    // One below on every metric flags all four violations.
    let tight = PerfBudget {
        max_dynamic_class_sites: Some(1),
        max_inline_runtime_helpers: Some(1),
        max_nested_loop_collections: Some(0),
        max_macro_calls: Some(1),
    };
    let res = report.check_budget(&tight);
    assert!(!res.ok);
    assert_eq!(res.violations.len(), 4);
}
