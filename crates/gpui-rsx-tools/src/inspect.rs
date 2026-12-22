//! Static RSX Inspector: explains GPUI calls, style override order, auto-ID triggers,
//! `key` effectiveness and `class` handling paths without running GPUI.
use crate::{byte_offset, discovery, mode_for};
use gpui_rsx_core::queries::static_class_literals;
use gpui_rsx_core::syntax::{RsxAttribute, RsxBody, RsxElement};
use gpui_rsx_core::{ClassMode, ClassOutcome, analyze_class};
use quote::ToTokens;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StyleStep {
    pub source: String,
    pub class: String,
    pub gpui_call: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overrides: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ElementInspection {
    pub tag: String,
    pub start: usize,
    pub end: usize,
    pub gpui_call: String,
    pub id_status: String,
    pub id_triggers: Vec<String>,
    pub key_status: String,
    pub class_path: String,
    pub styles: Vec<StyleStep>,
    pub runtime_expressions: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MacroInspection {
    pub macro_name: String,
    pub start: usize,
    pub end: usize,
    pub elements: Vec<ElementInspection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_error: Option<String>,
}

pub fn inspect_rust(source: &str, mode: ClassMode) -> Vec<MacroInspection> {
    let (calls, _) = discovery::scan(source, true);
    calls
        .into_iter()
        .map(|call| {
            let body = &source[call.start..call.end];
            let mut report = inspect_body(body, mode_for(&call.name, mode.clone()));
            report.macro_name = call.name;
            report.start = call.start;
            report.end = call.end;
            for el in &mut report.elements {
                el.start += call.start;
                el.end += call.start;
            }
            report
        })
        .collect()
}

pub fn inspect_body(source: &str, mode: ClassMode) -> MacroInspection {
    match syn::parse_str::<RsxBody>(source) {
        Ok(body) => {
            let semantic = gpui_rsx_core::analyze_semantics(&body, mode.clone());
            let mut elements = Vec::new();
            for sem in &semantic.elements {
                elements.push(inspect_element(
                    source,
                    sem.element,
                    sem.needs_id,
                    sem.dynamic_class,
                    &mode,
                ));
            }
            MacroInspection {
                macro_name: "rsx".to_owned(),
                start: 0,
                end: source.len(),
                elements,
                parse_error: None,
            }
        }
        Err(err) => MacroInspection {
            macro_name: "rsx".to_owned(),
            start: 0,
            end: source.len(),
            elements: Vec::new(),
            parse_error: Some(err.to_string()),
        },
    }
}

fn inspect_element(
    source: &str,
    el: &RsxElement,
    needs_id: bool,
    dynamic_class: bool,
    mode: &ClassMode,
) -> ElementInspection {
    let tag = el.name.to_string();
    let start = byte_offset(source, el.name.span(), false);
    let end = byte_offset(source, el.name.span(), true);

    let mut has_id = false;
    let mut has_key = false;
    let mut has_base = None;
    let mut id_triggers = Vec::new();
    let mut styles = Vec::new();
    let mut runtime_expressions = Vec::new();
    let mut has_static_class = false;
    let mut has_conditional_static = false;
    let mut seen_methods: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();

    if tag == "uniform_list" {
        id_triggers.push("uniform_list requires an element ID".to_owned());
    }

    for attr in &el.attributes {
        match attr {
            RsxAttribute::Value { name, value } => {
                let attr_name = name.to_string();
                if attr_name == "id" {
                    has_id = true;
                    if !matches!(value, syn::Expr::Lit(_)) {
                        runtime_expressions.push(format!("id={{{}}}", value.to_token_stream()));
                    }
                } else if attr_name == "key" {
                    has_key = true;
                    if !matches!(value, syn::Expr::Lit(_)) {
                        runtime_expressions.push(format!("key={{{}}}", value.to_token_stream()));
                    }
                } else if attr_name == "base" {
                    has_base = Some(value.to_token_stream().to_string());
                    runtime_expressions.push(format!("base={{{}}}", value.to_token_stream()));
                } else if attr_name == "class" {
                    if let Some(lits) = static_class_literals(value) {
                        has_static_class = true;
                        if !matches!(value, syn::Expr::Lit(_)) {
                            has_conditional_static = true;
                            runtime_expressions
                                .push(format!("class condition: {}", value.to_token_stream()));
                        }
                        for lit in lits {
                            collect_static_styles(
                                "class",
                                &lit.value(),
                                mode,
                                &mut seen_methods,
                                &mut styles,
                                &mut id_triggers,
                            );
                        }
                    } else {
                        runtime_expressions.push(format!("class={{{}}}", value.to_token_stream()));
                    }
                } else {
                    if is_stateful_attr_name(&attr_name) {
                        id_triggers.push(format!("attribute `{attr_name}`"));
                    }
                    if !matches!(value, syn::Expr::Lit(_)) {
                        runtime_expressions
                            .push(format!("{attr_name}={{{}}}", value.to_token_stream()));
                    }
                }
            }
            RsxAttribute::Flag(name) => {
                let attr_name = name.to_string();
                if is_stateful_attr_name(&attr_name) {
                    id_triggers.push(format!("flag `{attr_name}`"));
                }
            }
            RsxAttribute::WhenClass {
                condition,
                class_lit,
                ..
            } => {
                has_conditional_static = true;
                runtime_expressions.push(format!(
                    "whenClass condition: {}",
                    condition.to_token_stream()
                ));
                collect_static_styles(
                    "whenClass",
                    &class_lit.value(),
                    mode,
                    &mut seen_methods,
                    &mut styles,
                    &mut id_triggers,
                );
            }
            RsxAttribute::StateClass {
                method, class_lit, ..
            } => {
                let name = method.to_string();
                id_triggers.push(format!("state class `{name}`"));
                has_static_class = true;
                collect_static_styles(
                    &name,
                    &class_lit.value(),
                    mode,
                    &mut seen_methods,
                    &mut styles,
                    &mut id_triggers,
                );
            }
            _ => {}
        }
    }

    let gpui_call = if let Some(base) = has_base {
        format!("{base} (via base)")
    } else if let Some(args) = &el.args {
        let joined = args
            .iter()
            .map(|a| a.to_token_stream().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        if tag.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
            format!("{tag}::new({joined})")
        } else {
            format!("{tag}({joined})")
        }
    } else if gpui_rsx_core::queries::HTML_TAGS.contains(&tag.as_str()) {
        match tag.as_str() {
            "img" => "gpui::img(...)".to_owned(),
            "svg" => "gpui::svg()".to_owned(),
            "canvas" => "gpui::canvas(...)".to_owned(),
            "uniform_list" => "gpui::uniform_list(...)".to_owned(),
            _ => "gpui::div()".to_owned(),
        }
    } else {
        format!("{tag}::builder() / {tag}::new()")
    };

    let id_status = if has_id {
        "explicit `id` attribute".to_owned()
    } else if needs_id {
        if has_key {
            "auto-generated ID combined with `key`".to_owned()
        } else {
            "auto-generated source-span ID".to_owned()
        }
    } else {
        "none (stateless element)".to_owned()
    };

    let key_status = if !has_key {
        "none".to_owned()
    } else if has_id {
        "ignored (explicit `id` takes precedence)".to_owned()
    } else if needs_id {
        "active (combined into auto-ID)".to_owned()
    } else {
        "ignored (element does not require an ID)".to_owned()
    };

    let class_path = if dynamic_class {
        if let Some(path) = mode.dynamic_runtime_path() {
            format!(
                "runtime dynamic class (shared helper `{}`)",
                path.to_token_stream()
            )
        } else {
            "runtime dynamic class (inline helper `__rsx_apply_class`)".to_owned()
        }
    } else if has_conditional_static {
        "compile-time static branches".to_owned()
    } else if has_static_class {
        "compile-time static literal".to_owned()
    } else {
        "none".to_owned()
    };

    ElementInspection {
        tag,
        start,
        end,
        gpui_call,
        id_status,
        id_triggers,
        key_status,
        class_path,
        styles,
        runtime_expressions,
    }
}

fn collect_static_styles(
    source_attr: &str,
    classes: &str,
    mode: &ClassMode,
    seen: &mut std::collections::HashMap<String, String>,
    styles: &mut Vec<StyleStep>,
    id_triggers: &mut Vec<String>,
) {
    for class in classes.split_ascii_whitespace() {
        if class.starts_with("active:") || class.starts_with("focus:") {
            id_triggers.push(format!("stateful class `{class}`"));
        }
        let gpui_call = match analyze_class(class, mode.clone()).outcome {
            ClassOutcome::Supported(tokens) | ClassOutcome::PassThrough { tokens, .. } => {
                tokens.to_string()
            }
            ClassOutcome::Ignored { message } | ClassOutcome::Error { message } => {
                format!("/* {message} */")
            }
            _ => "/* unknown */".to_owned(),
        };
        let method_key = style_method_key(source_attr, class, &gpui_call);
        let overrides = seen.insert(method_key, class.to_owned());
        styles.push(StyleStep {
            source: source_attr.to_owned(),
            class: class.to_owned(),
            gpui_call,
            overrides,
        });
    }
}

fn style_method_key(source_attr: &str, class: &str, gpui_call: &str) -> String {
    let variant = class.rsplit_once(':').map_or("", |(v, _)| v);
    let method = gpui_call
        .trim_start_matches('.')
        .split('(')
        .next()
        .unwrap_or(gpui_call)
        .trim();
    format!("{source_attr}:{variant}:{method}")
}

fn is_stateful_attr_name(name: &str) -> bool {
    name.starts_with("on")
        || name.starts_with("on_")
        || matches!(
            name,
            "track_scroll" | "trackScroll" | "track_focus" | "trackFocus" | "tooltip"
        )
}

/// Formats a concise Markdown summary for LSP hover on a tag.
pub fn format_element_markdown(el: &ElementInspection) -> String {
    let mut out = format!("**RSX Inspector** `<{}>`\n\n", el.tag);
    out.push_str(&format!("- **GPUI call:** `{}`\n", el.gpui_call));
    out.push_str(&format!("- **ID:** {}", el.id_status));
    if !el.id_triggers.is_empty() {
        out.push_str(&format!(" (triggers: {})", el.id_triggers.join(", ")));
    }
    out.push('\n');
    if el.key_status != "none" {
        out.push_str(&format!("- **key:** {}\n", el.key_status));
    }
    out.push_str(&format!("- **class path:** {}\n", el.class_path));
    let overrides: Vec<_> = el
        .styles
        .iter()
        .filter_map(|s| {
            s.overrides
                .as_ref()
                .map(|prev| format!("`{}` overrides `{prev}`", s.class))
        })
        .collect();
    if !overrides.is_empty() {
        out.push_str(&format!(
            "- **style overrides:** {}\n",
            overrides.join("; ")
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_id_triggers_key_status_and_style_overrides() {
        let body = r#"<button key={item.id} onClick={handler} class="p-4 p-8 bg-blue-500">{"Go"}</button>"#;
        let report = inspect_body(body, ClassMode::PERMISSIVE);
        assert!(report.parse_error.is_none());
        let el = &report.elements[0];
        assert_eq!(el.tag, "button");
        assert!(el.id_status.contains("key"));
        assert!(el.id_triggers.iter().any(|t| t.contains("onClick")));
        assert!(el.key_status.starts_with("active"));
        assert_eq!(el.class_path, "compile-time static literal");
        assert_eq!(el.styles[1].overrides.as_deref(), Some("p-4"));
    }

    #[test]
    fn marks_dynamic_class_and_runtime_expressions() {
        let body = r#"<div class={dynamic_cls} id={row_id} />"#;
        let report = inspect_body(body, ClassMode::PERMISSIVE);
        let el = &report.elements[0];
        assert!(el.class_path.contains("inline helper"));
        assert!(
            el.runtime_expressions
                .iter()
                .any(|r| r.contains("dynamic_cls"))
        );
        assert!(el.runtime_expressions.iter().any(|r| r.contains("row_id")));
    }

    #[test]
    fn unparsable_bodies_report_a_parse_error_instead_of_elements() {
        let report = inspect_body("<div class=", ClassMode::PERMISSIVE);
        assert!(report.parse_error.is_some());
        assert!(report.elements.is_empty());
    }

    #[test]
    fn explicit_ids_take_precedence_over_keys_and_stateless_elements_need_none() {
        let explicit = inspect_body(
            r#"<div id="sidebar" key={k} onClick={h} />"#,
            ClassMode::PERMISSIVE,
        );
        let el = &explicit.elements[0];
        assert!(el.id_status.contains("explicit"));
        assert!(el.key_status.starts_with("ignored"));

        let stateless = inspect_body(r#"<div class="flex" />"#, ClassMode::PERMISSIVE);
        let el = &stateless.elements[0];
        assert!(el.id_status.contains("none"));
        assert_eq!(el.key_status, "none");
        assert!(el.id_triggers.is_empty());

        // A stateless element with a `key` reports the key as ignored too.
        let keyed = inspect_body(r#"<div key={k} />"#, ClassMode::PERMISSIVE);
        assert!(keyed.elements[0].key_status.starts_with("ignored"));
    }

    #[test]
    fn uniform_list_and_state_classes_trigger_auto_ids() {
        let report = inspect_body(r#"<uniform_list items={rows} />"#, ClassMode::PERMISSIVE);
        let el = &report.elements[0];
        assert!(el.id_triggers.iter().any(|t| t.contains("uniform_list")));
        assert!(el.id_status.contains("auto-generated"));

        // Stateful classes (`active:`/`focus:`) force an element ID.
        let stateful = inspect_body(
            r#"<div class="p-4 focus:bg-blue-500" />"#,
            ClassMode::PERMISSIVE,
        );
        let el = &stateful.elements[0];
        assert!(
            el.id_triggers
                .iter()
                .any(|t| t.contains("focus:bg-blue-500")),
            "{:?}",
            el.id_triggers
        );
    }

    #[test]
    fn gpui_call_reflects_tags_args_and_base_builders() {
        // Lowercase HTML tags without args map to gpui constructors.
        let div = inspect_body("<div />", ClassMode::PERMISSIVE);
        assert_eq!(div.elements[0].gpui_call, "gpui::div()");

        // Constructor args are preserved.
        let args = inspect_body(r#"<div(1, 2) />"#, ClassMode::PERMISSIVE);
        assert_eq!(args.elements[0].gpui_call, "div(1, 2)");

        // `base` takes precedence over every other construction path.
        let base = inspect_body(
            r#"<div base={make()} class="p-4" />"#,
            ClassMode::PERMISSIVE,
        );
        assert!(base.elements[0].gpui_call.contains("via base"));

        // Uppercase component tags with args render `::new(...)`.
        let comp = inspect_body(r#"<Card(title) />"#, ClassMode::PERMISSIVE);
        assert!(comp.elements[0].gpui_call.starts_with("Card::new("));
    }

    #[test]
    fn format_element_markdown_lists_overrides_and_triggers() {
        let body = r#"<button key={1} onClick={h} class="p-4 p-8" />"#;
        let report = inspect_body(body, ClassMode::PERMISSIVE);
        let md = format_element_markdown(&report.elements[0]);
        assert!(md.contains("`<button>`"), "{md}");
        assert!(md.contains("**GPUI call:**"), "{md}");
        assert!(md.contains("triggers:"), "{md}");
        assert!(md.contains("**key:**"), "{md}");
        assert!(md.contains("`p-8` overrides `p-4`"), "{md}");

        // Elements without keys, triggers or overrides stay compact.
        let plain = inspect_body(r#"<div class="flex" />"#, ClassMode::PERMISSIVE);
        let md = format_element_markdown(&plain.elements[0]);
        assert!(!md.contains("triggers:"), "{md}");
        assert!(!md.contains("**key:**"), "{md}");
        assert!(!md.contains("overrides"), "{md}");
    }

    #[test]
    fn conditional_and_state_class_paths_are_distinguished() {
        // whenClass yields compile-time static branches.
        let conditional = inspect_body(
            r##"<div whenClass={(active, "bg-blue-500")} />"##,
            ClassMode::PERMISSIVE,
        );
        assert_eq!(
            conditional.elements[0].class_path,
            "compile-time static branches"
        );

        // Elements without any class attribute have no class path.
        let bare = inspect_body("<div />", ClassMode::PERMISSIVE);
        assert_eq!(bare.elements[0].class_path, "none");
    }

    #[test]
    fn inspect_rust_offsets_point_into_the_original_source() {
        let source = "fn view() { rsx! { <button onClick={h} /> }; }";
        let reports = inspect_rust(source, ClassMode::PERMISSIVE);
        assert_eq!(reports.len(), 1);
        let report = &reports[0];
        assert_eq!(report.macro_name, "rsx");
        assert!(report.parse_error.is_none());
        let el = &report.elements[0];
        assert_eq!(&source[el.start..el.end], "button");
    }
}
