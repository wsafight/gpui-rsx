//! Runtime Inspector correlation: pairs live GPUI element snapshots (observed layout,
//! current state, and computed styles) with static RSX source analysis while keeping
//! runtime-observed facts explicitly separated from static inference.
use crate::LineIndex;
use crate::inspect::{ElementInspection, inspect_rust};
use gpui_rsx_core::ClassMode;
use gpui_rsx_core::syntax::{RsxAttribute, RsxBody, RsxElement};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RuntimeBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeState {
    pub visible: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focused: Option<bool>,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expanded: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RuntimeElementSnapshot {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub bounds: RuntimeBounds,
    pub state: RuntimeState,
    #[serde(default)]
    pub computed_style: BTreeMap<String, String>,
    #[serde(default)]
    pub path: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct RuntimeSnapshotDocument {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewport: Option<[f32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_id: Option<String>,
    pub elements: Vec<RuntimeElementSnapshot>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StaticSourceMatch {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub inspection: ElementInspection,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Provenance {
    pub layout: String,
    pub state: String,
    pub computed_style: String,
    pub source_mapping: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CorrelatedElement {
    pub id: String,
    pub selected: bool,
    pub runtime: RuntimeElementSnapshot,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_inferred: Option<StaticSourceMatch>,
    pub provenance: Provenance,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RuntimeInspectionReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewport: Option<[f32; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_id: Option<String>,
    pub elements: Vec<CorrelatedElement>,
}

/// Correlates a live runtime snapshot with static RSX source files.
/// Runtime fields (`bounds`, `state`, `computed_style`) are always marked `runtime-observed`,
/// while matched RSX definitions (`static_inferred`) are marked `static-inferred`.
pub fn correlate(
    snapshot: &RuntimeSnapshotDocument,
    files: &[(String, String)],
    mode: ClassMode,
) -> RuntimeInspectionReport {
    let mut index: BTreeMap<String, StaticSourceMatch> = BTreeMap::new();
    for (file, source) in files {
        let lines = LineIndex::new(source);
        let static_ids = extract_static_element_ids(source);
        let reports = inspect_rust(source, mode.clone());
        for macro_report in reports {
            for el in macro_report.elements {
                if let Some(id) = static_ids.get(&el.start) {
                    let (line, col) = lines.scalar_position(source, el.start);
                    index
                        .entry(id.clone())
                        .or_insert_with(|| StaticSourceMatch {
                            file: file.clone(),
                            line: line + 1,
                            column: col + 1,
                            inspection: el,
                        });
                }
            }
        }
    }

    let elements = snapshot
        .elements
        .iter()
        .map(|rt| {
            let matched = index.get(&rt.id).cloned();
            let source_mapping = if matched.is_some() {
                "static-inferred (matched by literal id)".to_owned()
            } else {
                "runtime-only (no literal static id match)".to_owned()
            };
            CorrelatedElement {
                id: rt.id.clone(),
                selected: snapshot.selected_id.as_deref() == Some(rt.id.as_str()),
                runtime: rt.clone(),
                static_inferred: matched,
                provenance: Provenance {
                    layout: "runtime-observed".to_owned(),
                    state: "runtime-observed".to_owned(),
                    computed_style: "runtime-observed".to_owned(),
                    source_mapping,
                },
            }
        })
        .collect();

    RuntimeInspectionReport {
        window: snapshot.window.clone(),
        viewport: snapshot.viewport,
        selected_id: snapshot.selected_id.clone(),
        elements,
    }
}

fn extract_static_element_ids(source: &str) -> BTreeMap<usize, String> {
    let mut map = BTreeMap::new();
    let (calls, _) = crate::discovery::scan(source, true);
    for call in calls {
        let body = &source[call.start..call.end];
        if let Ok(parsed) = syn::parse_str::<RsxBody>(body) {
            let semantic = gpui_rsx_core::analyze_semantics(&parsed, ClassMode::PERMISSIVE);
            for sem in &semantic.elements {
                collect_id_in_element(sem.element, body, call.start, &mut map);
            }
        }
    }
    map
}

fn collect_id_in_element(
    el: &RsxElement,
    body: &str,
    base_offset: usize,
    out: &mut BTreeMap<usize, String>,
) {
    for attr in &el.attributes {
        if let RsxAttribute::Value { name, value } = attr
            && name == "id"
            && let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) = value
        {
            let start = base_offset + crate::byte_offset(body, el.name.span(), false);
            out.insert(start, s.value());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correlate_separates_runtime_observed_facts_from_static_inference() {
        let source = r#"
fn view() {
    rsx! {
        <button id="deploy-btn" class="px-12 py-8 bg-teal-700 bg-sky-700" onClick={h}>
            {"Deploy"}
        </button>
    };
}
"#;
        let mut computed = BTreeMap::new();
        computed.insert("background".into(), "#0369a1".into());
        computed.insert("padding".into(), "8px 12px".into());
        let snapshot = RuntimeSnapshotDocument {
            window: Some("StoriesWorkbench".into()),
            viewport: Some([1080.0, 640.0]),
            selected_id: Some("deploy-btn".into()),
            elements: vec![
                RuntimeElementSnapshot {
                    id: "deploy-btn".into(),
                    role: Some("button".into()),
                    label: Some("Deploy".into()),
                    bounds: RuntimeBounds {
                        x: 20.0,
                        y: 40.0,
                        width: 140.0,
                        height: 36.0,
                    },
                    state: RuntimeState {
                        visible: true,
                        focused: Some(true),
                        disabled: false,
                        selected: None,
                        checked: None,
                        expanded: None,
                        value: None,
                    },
                    computed_style: computed,
                    path: vec!["root".into(), "deploy-btn".into()],
                },
                RuntimeElementSnapshot {
                    id: "dynamic-row-42".into(),
                    role: None,
                    label: None,
                    bounds: RuntimeBounds {
                        x: 0.0,
                        y: 80.0,
                        width: 320.0,
                        height: 36.0,
                    },
                    state: RuntimeState {
                        visible: true,
                        ..RuntimeState::default()
                    },
                    computed_style: BTreeMap::new(),
                    path: vec!["dynamic-row-42".into()],
                },
            ],
        };

        let report = correlate(
            &snapshot,
            &[("src/view.rs".into(), source.into())],
            ClassMode::PERMISSIVE,
        );
        assert_eq!(report.elements.len(), 2);
        let matched = &report.elements[0];
        assert!(matched.selected);
        assert_eq!(matched.provenance.layout, "runtime-observed");
        assert_eq!(
            matched.provenance.source_mapping,
            "static-inferred (matched by literal id)"
        );
        let static_match = matched.static_inferred.as_ref().unwrap();
        assert_eq!(static_match.file, "src/view.rs");
        assert_eq!(static_match.inspection.tag, "button");
        assert!(
            static_match
                .inspection
                .styles
                .iter()
                .any(|s| s.overrides.is_some())
        );

        let unmatched = &report.elements[1];
        assert!(!unmatched.selected);
        assert!(unmatched.static_inferred.is_none());
        assert_eq!(
            unmatched.provenance.source_mapping,
            "runtime-only (no literal static id match)"
        );
    }

    fn element(id: &str) -> RuntimeElementSnapshot {
        RuntimeElementSnapshot {
            id: id.into(),
            role: None,
            label: None,
            bounds: RuntimeBounds {
                x: 1.0,
                y: 2.0,
                width: 3.0,
                height: 4.0,
            },
            state: RuntimeState {
                visible: true,
                ..RuntimeState::default()
            },
            computed_style: BTreeMap::new(),
            path: Vec::new(),
        }
    }

    fn line_col(source: &str, needle: &str) -> (usize, usize) {
        let offset = source.find(needle).expect("needle present");
        let prefix = &source[..offset];
        let line = prefix.matches('\n').count() + 1;
        let column = prefix.rsplit('\n').next().unwrap().chars().count() + 1;
        (line, column)
    }

    #[test]
    fn snapshot_deserialization_applies_defaults_and_rejects_missing_required_fields() {
        let doc: RuntimeSnapshotDocument = serde_json::from_str(
            r#"{
                "elements": [{
                    "id": "root",
                    "bounds": { "x": 1.5, "y": 2.5, "width": 3.0, "height": 4.0 },
                    "state": { "visible": true }
                }]
            }"#,
        )
        .unwrap();
        assert_eq!(doc.window, None);
        assert_eq!(doc.viewport, None);
        assert_eq!(doc.selected_id, None);
        let el = &doc.elements[0];
        assert_eq!(el.role, None);
        assert_eq!(el.label, None);
        assert!(el.computed_style.is_empty());
        assert!(el.path.is_empty());
        assert_eq!(el.state.focused, None);
        assert!(!el.state.disabled);
        assert_eq!(el.state.selected, None);
        assert_eq!(el.state.checked, None);
        assert_eq!(el.state.expanded, None);
        assert_eq!(el.state.value, None);

        let serialized = serde_json::to_value(&doc).unwrap();
        assert!(serialized.get("window").is_none());
        assert!(serialized.get("viewport").is_none());
        assert!(serialized.get("selected_id").is_none());
        assert!(serialized["elements"][0].get("role").is_none());
        assert!(serialized["elements"][0].get("label").is_none());
        assert!(serialized["elements"][0]["state"].get("focused").is_none());
        assert!(serialized["elements"][0]["state"].get("selected").is_none());
        assert_eq!(
            serialized["elements"][0]["computed_style"],
            serde_json::json!({})
        );
        assert_eq!(serialized["elements"][0]["path"], serde_json::json!([]));

        // An empty element list is a valid snapshot document, but the field itself is required.
        let empty: RuntimeSnapshotDocument = serde_json::from_str(r#"{"elements": []}"#).unwrap();
        assert!(empty.elements.is_empty());
        assert_eq!(empty.window, None);
        assert!(serde_json::from_str::<RuntimeSnapshotDocument>("{}").is_err());

        // Required runtime fields are enforced.
        for invalid in [
            r#"{"elements":[{"id":"x","bounds":{"x":0,"y":0,"width":1,"height":1},"state":{}}]}"#,
            r#"{"elements":[{"bounds":{"x":0,"y":0,"width":1,"height":1},"state":{"visible":true}}]}"#,
            r#"{"elements":[{"id":"x","state":{"visible":true}}]}"#,
            r#"{"elements":[{"id":"x","bounds":{"x":0,"y":0,"width":1},"state":{"visible":true}}]}"#,
        ] {
            assert!(
                serde_json::from_str::<RuntimeSnapshotDocument>(invalid).is_err(),
                "expected failure for {invalid}"
            );
        }
    }

    #[test]
    fn matches_ids_across_files_keeps_first_duplicate_and_computes_locations() {
        let source_a = r#"fn view() {
    rsx! {
        <div id="shared"><button id="first-btn" class="p-4"/></div>
    };
}
"#;
        let source_b = r#"fn other() {
    rsx! {
        <div>
            <span id="shared" class="p-4"/>
            <span id="second-only" class="p-4"/>
        </div>
    };
}
"#;
        let snapshot = RuntimeSnapshotDocument {
            window: Some("Multi".into()),
            viewport: Some([800.0, 600.0]),
            selected_id: Some("second-only".into()),
            elements: vec![
                element("shared"),
                element("first-btn"),
                element("second-only"),
                element("missing"),
            ],
        };
        let report = correlate(
            &snapshot,
            &[
                ("src/a.rs".into(), source_a.into()),
                ("src/b.rs".into(), source_b.into()),
            ],
            ClassMode::PERMISSIVE,
        );
        assert_eq!(report.window.as_deref(), Some("Multi"));
        assert_eq!(report.viewport, Some([800.0, 600.0]));
        assert_eq!(report.selected_id.as_deref(), Some("second-only"));
        assert_eq!(report.elements.len(), 4);

        let shared = &report.elements[0];
        let shared_match = shared.static_inferred.as_ref().unwrap();
        assert_eq!(shared_match.file, "src/a.rs");
        assert_eq!(shared_match.inspection.tag, "div");
        assert_eq!(
            (shared_match.line, shared_match.column),
            line_col(source_a, "div id=\"shared\"")
        );

        let first = &report.elements[1];
        let first_match = first.static_inferred.as_ref().unwrap();
        assert_eq!(first_match.file, "src/a.rs");
        assert_eq!(first_match.inspection.tag, "button");
        assert_eq!(
            (first_match.line, first_match.column),
            line_col(source_a, "button id=\"first-btn\"")
        );

        let second = &report.elements[2];
        assert!(second.selected);
        let second_match = second.static_inferred.as_ref().unwrap();
        assert_eq!(second_match.file, "src/b.rs");
        assert_eq!(second_match.inspection.tag, "span");
        assert_eq!(
            (second_match.line, second_match.column),
            line_col(source_b, "span id=\"second-only\"")
        );

        let missing = &report.elements[3];
        assert!(!missing.selected);
        assert!(missing.static_inferred.is_none());
        assert_eq!(
            missing.provenance.source_mapping,
            "runtime-only (no literal static id match)"
        );
        for el in &report.elements {
            assert_eq!(el.provenance.layout, "runtime-observed");
            assert_eq!(el.provenance.state, "runtime-observed");
            assert_eq!(el.provenance.computed_style, "runtime-observed");
        }
    }

    #[test]
    fn unicode_columns_use_scalar_positions_and_nested_macros_are_indexed() {
        let source = "fn view(show: bool) {\n    rsx! {\n        <div id=\"outer\">{\"中文😀\"}<button id=\"unicode-btn\"/>{if show { rsx! { <span id=\"nested\"/> } }}</div>\n    };\n}\n";
        let snapshot = RuntimeSnapshotDocument {
            window: None,
            viewport: None,
            selected_id: None,
            elements: vec![element("outer"), element("unicode-btn"), element("nested")],
        };
        let report = correlate(
            &snapshot,
            &[("src/view.rs".into(), source.into())],
            ClassMode::PERMISSIVE,
        );
        let matched = |id: &str| {
            report
                .elements
                .iter()
                .find(|el| el.id == id)
                .and_then(|el| el.static_inferred.as_ref())
                .unwrap_or_else(|| panic!("missing static match for {id}"))
        };

        let unicode = matched("unicode-btn");
        assert_eq!(unicode.inspection.tag, "button");
        assert_eq!(
            (unicode.line, unicode.column),
            line_col(source, "button id=\"unicode-btn\"")
        );
        assert_eq!(unicode.line, 3);
        // "中文😀" precedes the button on the same line; scalar columns count each char once.
        assert!(unicode.column > 20);

        let nested = matched("nested");
        assert_eq!(nested.inspection.tag, "span");
        assert_eq!(
            (nested.line, nested.column),
            line_col(source, "span id=\"nested\"")
        );
        assert_eq!(matched("outer").inspection.tag, "div");
    }

    #[test]
    fn dynamic_ids_and_duplicate_ids_do_not_create_false_static_matches() {
        let source = r#"fn view() {
    rsx! {
        <div>
            <button id={row_id} class="p-4"/>
            <button id={format!("row-{}", 1)} class="p-4"/>
            <div id="dup" class="p-4"/>
            <div id="dup" class="p-4"/>
        </div>
    };
}
"#;
        let snapshot = RuntimeSnapshotDocument {
            window: None,
            viewport: None,
            selected_id: None,
            elements: vec![element("row-1"), element("dup")],
        };
        let report = correlate(
            &snapshot,
            &[("src/view.rs".into(), source.into())],
            ClassMode::PERMISSIVE,
        );
        assert!(report.elements[0].static_inferred.is_none());
        assert_eq!(
            report.elements[0].provenance.source_mapping,
            "runtime-only (no literal static id match)"
        );

        // Duplicate literal ids resolve to the first element in source order.
        let dup = report.elements[1].static_inferred.as_ref().unwrap();
        assert_eq!(dup.inspection.tag, "div");
        let first_dup = source.find("div id=\"dup\"").unwrap();
        let second_dup = source[first_dup + 1..].find("div id=\"dup\"").unwrap() + first_dup + 1;
        let first_line = source[..first_dup].matches('\n').count() + 1;
        let second_line = source[..second_dup].matches('\n').count() + 1;
        assert_eq!(dup.line, first_line);
        assert_ne!(dup.line, second_line);
    }

    #[test]
    fn unknown_selection_and_empty_snapshots_preserve_report_metadata() {
        let snapshot = RuntimeSnapshotDocument {
            window: Some("Empty".into()),
            viewport: Some([1024.0, 768.0]),
            selected_id: Some("ghost".into()),
            elements: vec![element("one"), element("two")],
        };
        let report = correlate(&snapshot, &[], ClassMode::PERMISSIVE);
        assert_eq!(report.window.as_deref(), Some("Empty"));
        assert_eq!(report.viewport, Some([1024.0, 768.0]));
        assert_eq!(report.selected_id.as_deref(), Some("ghost"));
        assert_eq!(report.elements.len(), 2);
        assert!(report.elements.iter().all(|el| !el.selected));
        assert!(
            report
                .elements
                .iter()
                .all(|el| el.static_inferred.is_none())
        );

        let empty = RuntimeSnapshotDocument {
            window: Some("Empty".into()),
            viewport: None,
            selected_id: None,
            elements: Vec::new(),
        };
        let report = correlate(&empty, &[], ClassMode::STRICT);
        assert!(report.elements.is_empty());
        assert_eq!(report.window.as_deref(), Some("Empty"));
    }

    #[test]
    fn runtime_fields_are_preserved_verbatim_in_correlated_output() {
        let mut computed = BTreeMap::new();
        computed.insert("z-index".into(), "10".into());
        computed.insert("background".into(), "#0369a1".into());
        let original = RuntimeElementSnapshot {
            id: "deploy".into(),
            role: Some("button".into()),
            label: Some("Deploy".into()),
            bounds: RuntimeBounds {
                x: 12.5,
                y: 24.25,
                width: 140.0,
                height: 36.5,
            },
            state: RuntimeState {
                visible: true,
                focused: Some(true),
                disabled: true,
                selected: Some(false),
                checked: Some(true),
                expanded: Some(false),
                value: Some("ready".into()),
            },
            computed_style: computed.clone(),
            path: vec!["root".into(), "toolbar".into(), "deploy".into()],
        };
        let snapshot = RuntimeSnapshotDocument {
            window: Some("Workbench".into()),
            viewport: Some([1080.0, 640.0]),
            selected_id: Some("deploy".into()),
            elements: vec![original.clone()],
        };
        let report = correlate(&snapshot, &[], ClassMode::PERMISSIVE);
        let element = &report.elements[0];
        assert!(element.selected);
        assert_eq!(element.runtime, original);
        assert_eq!(element.runtime.computed_style, computed);

        let serialized = serde_json::to_value(element).unwrap();
        assert_eq!(serialized["runtime"]["state"]["checked"], true);
        assert_eq!(serialized["runtime"]["state"]["expanded"], false);
        assert_eq!(serialized["runtime"]["state"]["value"], "ready");
        assert_eq!(serialized["runtime"]["bounds"]["y"], 24.25);
        // BTreeMap serialization is deterministic and sorted by key.
        let keys: Vec<_> = serialized["runtime"]["computed_style"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        assert_eq!(keys, vec!["background", "z-index"]);
        assert!(serialized.get("static_inferred").is_none());
    }
}
