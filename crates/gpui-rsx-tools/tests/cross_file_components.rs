//! Cross-file component index (`ComponentIndex`) and external-component diagnostics.
//! These behaviors back LSP go-to-definition, hover and workspace-wide prop checks.
use gpui_rsx_core::ClassMode;
use gpui_rsx_tools::components::{ComponentIndex, collect, parse_use_imports};
use gpui_rsx_tools::{
    analyze_rust_document_with_components, release_span_memory,
    update_rust_document_with_components,
};
use std::path::{Path, PathBuf};

struct TempTree {
    root: PathBuf,
}

impl TempTree {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("rsx-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn write(&self, relative: &str, contents: &str) -> PathBuf {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&path, contents).unwrap();
        path
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

const USER_CARD: &str = r#"
#[component]
pub struct UserCard {
    name: String,
    #[prop(default)]
    compact: bool,
}
"#;

#[test]
fn update_file_remove_file_and_scan_directory_track_component_files() {
    let tree = TempTree::new("scan");
    let card_path = tree.write("src/components/user_card.rs", USER_CARD);
    tree.write("src/plain.rs", "fn helper() {}\n");
    // Directories ignored by design.
    tree.write(
        "target/generated.rs",
        "#[component] pub struct Ignored { x: u8 }\n",
    );
    tree.write(
        "node_modules/lib.rs",
        "#[component] pub struct AlsoIgnored { x: u8 }\n",
    );

    let mut index = ComponentIndex::new();
    index.scan_directory(&tree.root);
    // Only the component file is indexed; plain.rs has no `component` attribute and
    // target/node_modules are skipped entirely.
    assert!(
        index
            .resolve(Some(&card_path), USER_CARD, "UserCard")
            .is_some()
    );

    // update_file removes entries once the attribute disappears.
    index.update_file(&card_path, "pub struct UserCard { name: String }\n");
    // resolve falls back to imports/qualified paths, which cannot match after removal.
    assert!(index.resolve(Some(&card_path), "", "UserCard").is_none());

    // Re-add through scan_directory, then remove_file drops it again.
    index.scan_directory(&tree.root);
    assert!(
        index
            .resolve(Some(&card_path), USER_CARD, "UserCard")
            .is_some()
    );
    index.remove_file(&card_path);
    assert!(
        index
            .resolve(Some(&card_path), USER_CARD, "UserCard")
            .is_none()
    );
}

#[test]
fn resolve_prefers_local_definitions_and_then_imports() {
    let tree = TempTree::new("resolve");
    let card_path = tree.write("src/components/user_card.rs", USER_CARD);
    let main_path = tree.write(
        "src/main.rs",
        "use crate::components::user_card::UserCard;\nfn view() {}\n",
    );
    let local_source = "#[component] pub struct Badge { label: String }\n";
    let badge_path = tree.write("src/badge.rs", local_source);

    let mut index = ComponentIndex::new();
    index.scan_directory(&tree.root);

    // 1. Local file hit wins.
    let (path, comp) = index
        .resolve(Some(&badge_path), local_source, "Badge")
        .unwrap();
    assert_eq!(path, badge_path.as_path());
    assert_eq!(comp.name, "Badge");

    // 2. Import resolution maps the local name back to the defining file.
    let main_source = std::fs::read_to_string(&main_path).unwrap();
    let (path, comp) = index
        .resolve(Some(&main_path), &main_source, "UserCard")
        .unwrap();
    assert_eq!(path, card_path.as_path());
    assert_eq!(comp.name, "UserCard");
    assert!(comp.props.iter().any(|p| p.name == "name" && p.required));

    // 3. A bare tag without a local definition or import does not resolve.
    assert!(
        index
            .resolve(Some(&main_path), &main_source, "Badge")
            .is_none()
    );
    assert!(
        index
            .resolve(Some(&main_path), &main_source, "Missing")
            .is_none()
    );
}

#[test]
fn resolve_supports_renames_qualified_paths_and_rejects_ambiguity() {
    let tree = TempTree::new("rename");
    tree.write("src/cards/user_card.rs", USER_CARD);
    tree.write("src/widgets/user_card.rs", USER_CARD);

    let mut index = ComponentIndex::new();
    index.scan_directory(&tree.root);

    // Renamed import: `Card` binds to `components path ::UserCard`.
    let source = "use crate::cards::user_card::UserCard as Card;\n";
    let (_, comp) = index.resolve(None, source, "Card").unwrap();
    assert_eq!(comp.name, "UserCard");
    // The original name is not in scope under the rename.
    assert!(index.resolve(None, source, "UserCard").is_none());

    // Two files define `UserCard`: unqualified import is ambiguous even with a unique
    // module hint, while a fully distinguishing hint resolves.
    let ambiguous = "use crate::user_card::UserCard;\n";
    assert!(index.resolve(None, ambiguous, "UserCard").is_none());
    let precise = "use crate::cards::user_card::UserCard;\n";
    let (path, _) = index.resolve(None, precise, "UserCard").unwrap();
    assert!(path.ends_with(Path::new("cards").join("user_card.rs")));

    // Qualified tag without an import.
    let (path, _) = index
        .resolve(None, "", "crate::widgets::user_card::UserCard")
        .unwrap();
    assert!(path.ends_with(Path::new("widgets").join("user_card.rs")));
}

#[test]
fn resolve_handles_nested_module_components() {
    let tree = TempTree::new("nested");
    tree.write(
        "src/ui/mod.rs",
        "mod inner {\n    #[component]\n    pub struct Row { id: u8 }\n}\n",
    );

    let mut index = ComponentIndex::new();
    index.scan_directory(&tree.root);

    let (_, comp) = index.resolve(None, "", "ui::inner::Row").unwrap();
    assert_eq!(comp.name, "inner::Row");
}

#[test]
fn visible_components_merge_local_and_imported_with_aliases() {
    let tree = TempTree::new("visible");
    tree.write("src/components/user_card.rs", USER_CARD);
    let local = "#[component] pub struct Badge { label: String }\n";
    let main_path = tree.write(
        "src/main.rs",
        &format!("use crate::components::user_card::UserCard as Card;\n{local}"),
    );
    let main_source = std::fs::read_to_string(&main_path).unwrap();

    let mut index = ComponentIndex::new();
    index.scan_directory(&tree.root);

    let visible = index.visible_components(Some(&main_path), &main_source);
    let mut names: Vec<_> = visible.iter().map(|(name, _, _)| name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["Badge", "Card"]);
    // The alias carries the resolved component's props under its local name.
    let aliased = visible.iter().find(|(name, _, _)| name == "Card").unwrap();
    assert_eq!(aliased.2.name, "Card");
    assert!(aliased.2.props.iter().any(|p| p.name == "name"));
}

#[test]
fn parse_use_imports_covers_groups_self_renames_and_globs() {
    let imports = parse_use_imports(
        "use std::fmt::{self, Display};\n\
         use crate::ui::Card as Tile;\n\
         use crate::widgets::*;\n\
         use plain::Simple;\n",
    );
    assert_eq!(imports["fmt"], vec!["std", "fmt"]);
    assert_eq!(imports["Display"], vec!["std", "fmt", "Display"]);
    assert_eq!(imports["Tile"], vec!["crate", "ui", "Card"]);
    assert_eq!(imports["Simple"], vec!["plain", "Simple"]);
    // Globs bind nothing and invalid Rust yields an empty map.
    assert!(!imports.contains_key("widgets"));
    assert!(parse_use_imports("not valid rust {{{").is_empty());
}

#[test]
fn external_components_report_missing_props_across_file_boundaries() {
    let component_source = "#[component] pub struct UserCard { name: String }\n";
    let external = collect(component_source);

    let usage = "fn view(){rsx!{<UserCard/>};}";
    let without_external = gpui_rsx_tools::analyze_rust_document(usage, ClassMode::PERMISSIVE);
    assert!(
        !without_external
            .diagnostics
            .iter()
            .any(|d| d.code.as_deref() == Some("rsx/missing-component-prop"))
    );

    let with_external =
        analyze_rust_document_with_components(usage, ClassMode::PERMISSIVE, &external);
    let missing: Vec<_> = with_external
        .diagnostics
        .iter()
        .filter(|d| d.code.as_deref() == Some("rsx/missing-component-prop"))
        .collect();
    assert_eq!(missing.len(), 1, "{:?}", with_external.diagnostics);
    assert!(missing[0].message.contains("`name`"));

    // Supplying the prop satisfies the external component.
    let satisfied = "fn view(){rsx!{<UserCard name={n}/>};}";
    let clean = analyze_rust_document_with_components(satisfied, ClassMode::PERMISSIVE, &external);
    assert!(
        !clean
            .diagnostics
            .iter()
            .any(|d| d.code.as_deref() == Some("rsx/missing-component-prop"))
    );
}

#[test]
fn incremental_updates_with_external_components_match_a_full_reanalysis() {
    let component_source = "#[component] pub struct UserCard { name: String }\n";
    let external = collect(component_source);

    let initial = "fn view(){rsx!{<UserCard/>};}".to_owned();
    let satisfy_prop = "fn view(){rsx!{<UserCard name={n}/>};}".to_owned();
    let break_again = "fn view(){rsx!{<div><UserCard/></div>};}".to_owned();

    let mut source = initial.clone();
    let mut previous =
        analyze_rust_document_with_components(&source, ClassMode::PERMISSIVE, &external);
    for edited in [satisfy_prop, break_again, initial] {
        let updated = update_rust_document_with_components(
            &edited,
            ClassMode::PERMISSIVE,
            &source,
            &previous,
            &external,
        );
        let full = analyze_rust_document_with_components(&edited, ClassMode::PERMISSIVE, &external);
        assert_eq!(updated.diagnostics, full.diagnostics, "source: {edited}");
        assert_eq!(updated.calls, full.calls);
        assert_eq!(updated.components, full.components);
        assert_eq!(updated.class_tokens, full.class_tokens);
        source = edited;
        previous = updated;
        release_span_memory();
    }
}

#[test]
fn local_definitions_shadow_same_named_external_components() {
    // A same-named local definition wins over the external entry for diagnostics,
    // because merge_components never overwrites local names.
    let external = collect("#[component] pub struct Card { title: String, count: usize }\n");
    let source = "#[component] struct Card { title: String }\nfn view(){rsx!{<Card/>};}";
    let analysis = analyze_rust_document_with_components(source, ClassMode::PERMISSIVE, &external);
    let prop_errors: Vec<_> = analysis
        .diagnostics
        .iter()
        .filter(|d| d.code.as_deref() == Some("rsx/missing-component-prop"))
        .collect();
    assert_eq!(prop_errors.len(), 1);
    // Only the local `title` is required; `count` from the external shadowed copy is not.
    assert!(prop_errors[0].message.contains("`title`"));
    assert!(!prop_errors[0].message.contains("`count`"));
}
