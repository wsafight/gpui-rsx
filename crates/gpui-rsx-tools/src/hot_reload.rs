//! State-preserving hot-reload compatibility analysis: compares struct and enum layouts
//! across two Rust source revisions to decide whether a hot-patch can preserve live view
//! state or must warn and fall back to a clean application restart.
use quote::ToTokens;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct IncompatibleChange {
    pub type_name: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PatchCompatibilityReport {
    pub compatible: bool,
    pub action: String,
    pub reasons: Vec<IncompatibleChange>,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TypeLayout {
    kind: &'static str,
    generics: String,
    members: Vec<String>,
}

/// Compares the state type layouts (`struct` and `enum` definitions) between `before` and
/// `after`. Style, layout, or `Render` body edits keep `compatible == true` (`action = "hot-patch"`);
/// adding, removing, reordering, or retyping fields/variants returns `compatible == false`
/// (`action = "restart"`) with explicit reasons.
pub fn check_state_compatibility(
    before: &str,
    after: &str,
) -> Result<PatchCompatibilityReport, String> {
    let before_ast = syn::parse_file(before).map_err(|e| format!("invalid before source: {e}"))?;
    let after_ast = syn::parse_file(after).map_err(|e| format!("invalid after source: {e}"))?;

    let before_types = collect_type_layouts(&before_ast.items, "");
    let after_types = collect_type_layouts(&after_ast.items, "");

    let mut reasons = Vec::new();
    for (name, old_layout) in &before_types {
        match after_types.get(name) {
            None => reasons.push(IncompatibleChange {
                type_name: name.clone(),
                detail: format!("{} `{name}` was removed", old_layout.kind),
            }),
            Some(new_layout) => {
                if old_layout.kind != new_layout.kind {
                    reasons.push(IncompatibleChange {
                        type_name: name.clone(),
                        detail: format!(
                            "`{name}` changed from {} to {}",
                            old_layout.kind, new_layout.kind
                        ),
                    });
                } else if old_layout.generics != new_layout.generics {
                    reasons.push(IncompatibleChange {
                        type_name: name.clone(),
                        detail: format!(
                            "generics changed from `{}` to `{}`",
                            old_layout.generics, new_layout.generics
                        ),
                    });
                } else if old_layout.members != new_layout.members {
                    reasons.push(IncompatibleChange {
                        type_name: name.clone(),
                        detail: format!(
                            "state layout changed: [{}] -> [{}]",
                            old_layout.members.join(", "),
                            new_layout.members.join(", ")
                        ),
                    });
                }
            }
        }
    }

    if reasons.is_empty() {
        Ok(PatchCompatibilityReport {
            compatible: true,
            action: "hot-patch".to_owned(),
            reasons,
            message: "State layout is unchanged; safe to hot-patch while preserving input, selection, and scroll state.".to_owned(),
        })
    } else {
        let summary = reasons
            .iter()
            .map(|r| format!("{}: {}", r.type_name, r.detail))
            .collect::<Vec<_>>()
            .join("; ");
        Ok(PatchCompatibilityReport {
            compatible: false,
            action: "restart".to_owned(),
            reasons,
            message: format!(
                "Incompatible state layout detected ({summary}); falling back to full restart."
            ),
        })
    }
}

fn collect_type_layouts(items: &[syn::Item], prefix: &str) -> BTreeMap<String, TypeLayout> {
    let mut out = BTreeMap::new();
    for item in items {
        match item {
            syn::Item::Struct(s) => {
                let name = qualified_name(prefix, &s.ident.to_string());
                let members = match &s.fields {
                    syn::Fields::Named(fields) => fields
                        .named
                        .iter()
                        .map(|f| {
                            format!(
                                "{}: {}",
                                f.ident.as_ref().map(|i| i.to_string()).unwrap_or_default(),
                                normalize_tokens(&f.ty)
                            )
                        })
                        .collect(),
                    syn::Fields::Unnamed(fields) => fields
                        .unnamed
                        .iter()
                        .enumerate()
                        .map(|(i, f)| format!("{i}: {}", normalize_tokens(&f.ty)))
                        .collect(),
                    syn::Fields::Unit => Vec::new(),
                };
                out.insert(
                    name,
                    TypeLayout {
                        kind: "struct",
                        generics: normalize_tokens(&s.generics),
                        members,
                    },
                );
            }
            syn::Item::Enum(e) => {
                let name = qualified_name(prefix, &e.ident.to_string());
                let members = e.variants.iter().map(normalize_tokens).collect();
                out.insert(
                    name,
                    TypeLayout {
                        kind: "enum",
                        generics: normalize_tokens(&e.generics),
                        members,
                    },
                );
            }
            syn::Item::Mod(m) => {
                if let Some((_, sub_items)) = &m.content {
                    let next = qualified_name(prefix, &m.ident.to_string());
                    out.extend(collect_type_layouts(sub_items, &next));
                }
            }
            _ => {}
        }
    }
    out
}

fn qualified_name(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_owned()
    } else {
        format!("{prefix}::{name}")
    }
}

fn normalize_tokens<T: ToTokens>(node: &T) -> String {
    node.to_token_stream().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_and_layout_edits_are_hot_patch_compatible() {
        let before = r#"
struct EditorView {
    query: String,
    selected: usize,
}
impl EditorView {
    fn render(&self) {
        rsx! { <div class="p-8 bg-zinc-900">{"v1"}</div> };
    }
}
"#;
        let after = r#"
struct EditorView {
    query: String,
    selected: usize,
}
impl EditorView {
    fn render(&self) {
        rsx! { <div class="p-16 bg-teal-900 flex flex-col gap-8">{"v2"}</div> };
    }
}
"#;
        let report = check_state_compatibility(before, after).unwrap();
        assert!(report.compatible);
        assert_eq!(report.action, "hot-patch");
        assert!(report.reasons.is_empty());
    }

    #[test]
    fn struct_field_change_triggers_restart_fallback() {
        let before = r#"
struct EditorView {
    query: String,
    selected: usize,
}
"#;
        let after = r#"
struct EditorView {
    query: String,
    selected: usize,
    pinned: bool,
}
"#;
        let report = check_state_compatibility(before, after).unwrap();
        assert!(!report.compatible);
        assert_eq!(report.action, "restart");
        assert_eq!(report.reasons.len(), 1);
        assert_eq!(report.reasons[0].type_name, "EditorView");
        assert!(report.message.contains("falling back to full restart"));
    }

    #[test]
    fn field_reordering_renaming_and_retyping_require_restart() {
        let before = "struct EditorView { query: String, selected: usize }";
        for (label, after) in [
            (
                "reordered",
                "struct EditorView { selected: usize, query: String }",
            ),
            (
                "renamed",
                "struct EditorView { query: String, cursor: usize }",
            ),
            (
                "retyped",
                "struct EditorView { query: String, selected: u64 }",
            ),
            ("removed", "struct EditorView { query: String }"),
        ] {
            let report = check_state_compatibility(before, after).unwrap();
            assert!(!report.compatible, "{label}");
            assert_eq!(report.action, "restart", "{label}");
            assert_eq!(report.reasons.len(), 1, "{label}");
            assert_eq!(report.reasons[0].type_name, "EditorView", "{label}");
            assert!(
                report.reasons[0].detail.contains("state layout changed"),
                "{label}: {}",
                report.reasons[0].detail
            );
        }
    }

    #[test]
    fn enum_variant_changes_require_restart() {
        let base = "enum Mode { Idle, Running(u32), Done { ok: bool } }";
        for (label, after) in [
            (
                "added variant",
                "enum Mode { Idle, Running(u32), Done { ok: bool }, Failed(String) }",
            ),
            ("removed variant", "enum Mode { Idle, Running(u32) }"),
            (
                "reordered variants",
                "enum Mode { Running(u32), Idle, Done { ok: bool } }",
            ),
            (
                "retyped tuple payload",
                "enum Mode { Idle, Running(u64), Done { ok: bool } }",
            ),
            (
                "changed named payload",
                "enum Mode { Idle, Running(u32), Done { ok: bool, code: u32 } }",
            ),
            (
                "changed payload shape",
                "enum Mode { Idle, Running { value: u32 }, Done { ok: bool } }",
            ),
        ] {
            let report = check_state_compatibility(base, after).unwrap();
            assert!(!report.compatible, "{label}");
            assert_eq!(report.action, "restart", "{label}");
            assert_eq!(report.reasons.len(), 1, "{label}");
            assert_eq!(report.reasons[0].type_name, "Mode", "{label}");
            assert!(
                report.reasons[0].detail.contains("state layout changed"),
                "{label}: {}",
                report.reasons[0].detail
            );
        }
        let unchanged = check_state_compatibility(base, base).unwrap();
        assert!(unchanged.compatible, "identical enums stay compatible");
        assert_eq!(unchanged.action, "hot-patch");
    }

    #[test]
    fn type_kind_generic_and_removal_changes_require_restart() {
        let kind =
            check_state_compatibility("struct State { value: u32 }", "enum State { Value(u32) }")
                .unwrap();
        assert!(!kind.compatible);
        assert_eq!(kind.action, "restart");
        assert_eq!(kind.reasons[0].type_name, "State");
        assert!(
            kind.reasons[0]
                .detail
                .contains("changed from struct to enum")
        );

        let generics = check_state_compatibility(
            "struct Store<T> { items: Vec<T> }",
            "struct Store<T, U> { items: Vec<T> }",
        )
        .unwrap();
        assert!(!generics.compatible);
        assert!(generics.reasons[0].detail.contains("generics changed"));

        let removed = check_state_compatibility(
            "struct Removed { a: u32 }\nstruct Kept { b: u32 }",
            "struct Kept { b: u32 }",
        )
        .unwrap();
        assert!(!removed.compatible);
        assert_eq!(removed.reasons.len(), 1);
        assert_eq!(removed.reasons[0].type_name, "Removed");
        assert!(removed.reasons[0].detail.contains("was removed"));
    }

    #[test]
    fn added_types_and_non_state_items_are_compatible() {
        let before = r#"
struct EditorView { query: String }
fn render() { let _ = "v1"; }
impl EditorView {
    fn helper(&self) -> usize { 1 }
}
const LIMIT: usize = 1;
"#;
        let after = r#"
struct EditorView { query: String }
struct NewHelper { cache: Vec<String> }
fn render() { let _ = "v2"; }
impl EditorView {
    fn helper(&self) -> usize { 2 }
}
const LIMIT: usize = 2;
"#;
        let report = check_state_compatibility(before, after).unwrap();
        assert!(report.compatible);
        assert_eq!(report.action, "hot-patch");
        assert!(report.reasons.is_empty());
    }

    #[test]
    fn nested_module_types_are_qualified_and_compared() {
        let before = "mod state { pub struct Inner { pub count: u32 } }";
        let after = "mod state { pub struct Inner { pub count: u32, pub dirty: bool } }";
        let report = check_state_compatibility(before, after).unwrap();
        assert!(!report.compatible);
        assert_eq!(report.reasons.len(), 1);
        assert_eq!(report.reasons[0].type_name, "state::Inner");

        let moved = check_state_compatibility(
            "struct Inner { count: u32 }",
            "mod state { pub struct Inner { count: u32 } }",
        )
        .unwrap();
        assert!(!moved.compatible);
        assert_eq!(moved.reasons.len(), 1);
        assert_eq!(moved.reasons[0].type_name, "Inner");
        assert!(moved.reasons[0].detail.contains("was removed"));
    }

    #[test]
    fn formatting_comments_and_tuple_structs_are_tracked_by_tokens() {
        let before = "struct Pair(u32, String); struct Marker;";
        let after = r#"
// formatting and doc comments do not alter the layout
struct Pair(
    u32,
    /// second element
    String,
);
struct Marker;
"#;
        let report = check_state_compatibility(before, after).unwrap();
        assert!(report.compatible, "{report:?}");

        let changed =
            check_state_compatibility(before, "struct Pair(u32, u64); struct Marker;").unwrap();
        assert!(!changed.compatible);
        assert_eq!(changed.reasons[0].type_name, "Pair");
        assert!(changed.reasons[0].detail.contains("state layout changed"));
    }

    #[test]
    fn invalid_sources_and_empty_inputs_are_handled() {
        let empty = check_state_compatibility("", "").unwrap();
        assert!(empty.compatible);
        assert_eq!(empty.action, "hot-patch");

        let err = check_state_compatibility("struct Broken {", "").unwrap_err();
        assert!(err.contains("invalid before source"), "{err}");
        let err = check_state_compatibility("", "fn (").unwrap_err();
        assert!(err.contains("invalid after source"), "{err}");
    }

    #[test]
    fn report_serializes_and_round_trips() {
        let report =
            check_state_compatibility("struct View { value: u32 }", "struct View { value: u64 }")
                .unwrap();
        let json = serde_json::to_value(&report).unwrap();
        assert_eq!(json["compatible"], false);
        assert_eq!(json["action"], "restart");
        assert_eq!(json["reasons"][0]["type_name"], "View");
        assert!(json["message"].as_str().unwrap().contains("View"));
        let round: PatchCompatibilityReport = serde_json::from_value(json).unwrap();
        assert_eq!(round, report);
    }
}
