//! Static project performance report: counts dynamic class call sites, repeated inline
//! helpers and nested loop collections per file.
use crate::{discovery, mode_for};
use gpui_rsx_core::ClassMode;
use gpui_rsx_core::syntax::{RsxBody, RsxNode};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FilePerfMetrics {
    pub file: String,
    pub macro_calls: usize,
    pub dynamic_class_sites: usize,
    pub inline_runtime_helpers: usize,
    pub loop_collections: usize,
    pub nested_loop_collections: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PerfReport {
    /// Explicitly distinguishes static call-site counts from measured runtime timings.
    pub measurement_kind: String,
    pub total_files: usize,
    pub total_macro_calls: usize,
    pub total_dynamic_class_sites: usize,
    pub total_inline_runtime_helpers: usize,
    pub total_loop_collections: usize,
    pub total_nested_loop_collections: usize,
    pub recommendations: Vec<String>,
    pub files: Vec<FilePerfMetrics>,
}

pub fn analyze_file(file: &str, source: &str, mode: ClassMode) -> FilePerfMetrics {
    let mut metrics = FilePerfMetrics {
        file: file.to_owned(),
        ..Default::default()
    };
    if !source.contains("rsx") {
        return metrics;
    }
    let (calls, _) = discovery::scan(source, true);
    metrics.macro_calls = calls.len();
    for call in &calls {
        let body_src = &source[call.start..call.end];
        let Ok(body) = syn::parse_str::<RsxBody>(body_src) else {
            continue;
        };
        let call_mode = mode_for(&call.name, mode.clone());
        let semantic = gpui_rsx_core::analyze_semantics(&body, call_mode);
        let dynamic_in_body = semantic.elements.iter().filter(|e| e.dynamic_class).count();
        metrics.dynamic_class_sites += dynamic_in_body;
        if semantic.uses_inline_runtime {
            metrics.inline_runtime_helpers += 1;
        }
        let (loops, nested) = count_loops(&body);
        metrics.loop_collections += loops;
        metrics.nested_loop_collections += nested;
    }
    metrics
}

pub fn summarize(files: Vec<FilePerfMetrics>) -> PerfReport {
    let mut total_macro_calls = 0;
    let mut total_dynamic_class_sites = 0;
    let mut total_inline_runtime_helpers = 0;
    let mut total_loop_collections = 0;
    let mut total_nested_loop_collections = 0;
    for f in &files {
        total_macro_calls += f.macro_calls;
        total_dynamic_class_sites += f.dynamic_class_sites;
        total_inline_runtime_helpers += f.inline_runtime_helpers;
        total_loop_collections += f.loop_collections;
        total_nested_loop_collections += f.nested_loop_collections;
    }
    let mut recommendations = Vec::new();
    if total_inline_runtime_helpers >= 2 {
        recommendations.push(format!(
            "{total_inline_runtime_helpers} macro call sites emit duplicate inline `__rsx_apply_class` helpers. Generate `gpui_rsx::rsx_runtime!()` once and configure `[options] dynamic-runtime = \"rsx_runtime\"` in `rsx.toml` to share one helper."
        ));
    }
    if total_nested_loop_collections > 0 {
        recommendations.push(format!(
            "{total_nested_loop_collections} nested RSX `for` loop collection(s) detected. Consider extracting inner lists or using `uniform_list` for large datasets."
        ));
    }
    PerfReport {
        measurement_kind: "static-call-site-counts".to_owned(),
        total_files: files.len(),
        total_macro_calls,
        total_dynamic_class_sites,
        total_inline_runtime_helpers,
        total_loop_collections,
        total_nested_loop_collections,
        recommendations,
        files,
    }
}

fn count_loops(body: &RsxBody) -> (usize, usize) {
    fn walk_nodes(nodes: &[RsxNode], depth: usize, loops: &mut usize, nested: &mut usize) {
        for node in nodes {
            match node {
                RsxNode::For { body, .. } => {
                    *loops += 1;
                    if depth > 0 {
                        *nested += 1;
                    }
                    walk_nodes(body, depth + 1, loops, nested);
                }
                RsxNode::Element(el) => walk_nodes(&el.children, depth, loops, nested),
                RsxNode::Fragment(children) => walk_nodes(children, depth, loops, nested),
                _ => {}
            }
        }
    }
    let mut loops = 0;
    let mut nested = 0;
    match body {
        RsxBody::Single(el) => walk_nodes(&el.children, 0, &mut loops, &mut nested),
        RsxBody::Fragment(children) => walk_nodes(children, 0, &mut loops, &mut nested),
        _ => {}
    }
    (loops, nested)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_dynamic_sites_inline_helpers_and_nested_loops() {
        let source = r#"
            fn a(cls: &str) { rsx! { <div class={cls}>{for x in xs { <div>{for y in ys { <span/> }}</div> }}</div> }; }
            fn b(cls: &str) { rsx! { <div class={cls} /> }; }
        "#;
        let m = analyze_file("src/main.rs", source, ClassMode::PERMISSIVE);
        assert_eq!(m.macro_calls, 2);
        assert_eq!(m.dynamic_class_sites, 2);
        assert_eq!(m.inline_runtime_helpers, 2);
        assert_eq!(m.loop_collections, 2);
        assert_eq!(m.nested_loop_collections, 1);
        let report = summarize(vec![m]);
        assert_eq!(report.measurement_kind, "static-call-site-counts");
        assert_eq!(report.recommendations.len(), 2);
    }
}
