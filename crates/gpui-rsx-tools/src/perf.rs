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

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PerfBudget {
    #[serde(default)]
    pub max_dynamic_class_sites: Option<usize>,
    #[serde(default)]
    pub max_inline_runtime_helpers: Option<usize>,
    #[serde(default)]
    pub max_nested_loop_collections: Option<usize>,
    #[serde(default)]
    pub max_macro_calls: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PerfCheckResult {
    pub ok: bool,
    pub violations: Vec<String>,
}

impl PerfReport {
    /// Evaluates the report against an explicit static performance budget.
    pub fn check_budget(&self, budget: &PerfBudget) -> PerfCheckResult {
        let mut violations = Vec::new();
        if let Some(max) = budget.max_dynamic_class_sites
            && self.total_dynamic_class_sites > max
        {
            violations.push(format!(
                "dynamic class sites {} exceeds budget {}",
                self.total_dynamic_class_sites, max
            ));
        }
        if let Some(max) = budget.max_inline_runtime_helpers
            && self.total_inline_runtime_helpers > max
        {
            violations.push(format!(
                "inline runtime helpers {} exceeds budget {}",
                self.total_inline_runtime_helpers, max
            ));
        }
        if let Some(max) = budget.max_nested_loop_collections
            && self.total_nested_loop_collections > max
        {
            violations.push(format!(
                "nested loop collections {} exceeds budget {}",
                self.total_nested_loop_collections, max
            ));
        }
        if let Some(max) = budget.max_macro_calls
            && self.total_macro_calls > max
        {
            violations.push(format!(
                "macro calls {} exceeds budget {}",
                self.total_macro_calls, max
            ));
        }
        PerfCheckResult {
            ok: violations.is_empty(),
            violations,
        }
    }

    /// Compares this report against a saved baseline report, flagging regressions.
    pub fn compare_baseline(&self, baseline: &PerfReport) -> PerfCheckResult {
        self.check_budget(&PerfBudget {
            max_dynamic_class_sites: Some(baseline.total_dynamic_class_sites),
            max_inline_runtime_helpers: Some(baseline.total_inline_runtime_helpers),
            max_nested_loop_collections: Some(baseline.total_nested_loop_collections),
            max_macro_calls: None,
        })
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

    #[test]
    fn files_without_macros_or_rsx_report_zero_metrics() {
        let plain = analyze_file("src/plain.rs", "fn helper() {}", ClassMode::PERMISSIVE);
        assert_eq!(
            plain,
            FilePerfMetrics {
                file: "src/plain.rs".into(),
                ..Default::default()
            }
        );

        let no_rsx = analyze_file(
            "src/view.rs",
            "fn view() { println!(\"hi\"); }",
            ClassMode::PERMISSIVE,
        );
        assert_eq!(no_rsx.macro_calls, 0);

        // Unparsable macro bodies are skipped rather than panicking.
        let broken = analyze_file(
            "src/broken.rs",
            "fn view() { rsx! { <div class= }; }",
            ClassMode::PERMISSIVE,
        );
        assert_eq!(broken.macro_calls, 1);
        assert_eq!(broken.dynamic_class_sites, 0);
    }

    #[test]
    fn recommendations_follow_their_thresholds() {
        // A single inline helper is fine — duplicates start at two call sites.
        let one_helper = r#"fn a(cls: &str) { rsx! { <div class={cls} /> }; }"#;
        let report = summarize(vec![analyze_file(
            "a.rs",
            one_helper,
            ClassMode::PERMISSIVE,
        )]);
        assert!(
            report.recommendations.is_empty(),
            "{:?}",
            report.recommendations
        );
        assert_eq!(report.total_inline_runtime_helpers, 1);

        // Static-only bodies never emit inline helpers.
        let static_only = r#"fn a() { rsx! { <div class="flex" /> }; }"#;
        let metrics = analyze_file("b.rs", static_only, ClassMode::PERMISSIVE);
        assert_eq!(metrics.inline_runtime_helpers, 0);
        assert_eq!(metrics.dynamic_class_sites, 0);

        // Sibling (non-nested) loops are counted but never flagged as nested.
        let siblings =
            r#"fn a() { rsx! { <div>{for x in xs { <span/> }}{for y in ys { <span/> }}</div> }; }"#;
        let metrics = analyze_file("c.rs", siblings, ClassMode::PERMISSIVE);
        assert_eq!(metrics.loop_collections, 2);
        assert_eq!(metrics.nested_loop_collections, 0);
        let report = summarize(vec![metrics]);
        assert!(
            report.recommendations.is_empty(),
            "{:?}",
            report.recommendations
        );
    }

    #[test]
    fn summarize_aggregates_totals_across_files() {
        let a = analyze_file(
            "a.rs",
            r#"fn a(cls: &str) { rsx! { <div class={cls} /> }; }"#,
            ClassMode::PERMISSIVE,
        );
        let b = analyze_file(
            "b.rs",
            r#"fn b(cls: &str) { rsx! { <div class={cls} /> }; }"#,
            ClassMode::PERMISSIVE,
        );
        let report = summarize(vec![a, b]);
        assert_eq!(report.total_files, 2);
        assert_eq!(report.total_macro_calls, 2);
        assert_eq!(report.total_dynamic_class_sites, 2);
        assert_eq!(report.total_inline_runtime_helpers, 2);
        // Exactly one recommendation: duplicated inline helpers, no nested loops.
        assert_eq!(report.recommendations.len(), 1);
        assert!(report.recommendations[0].contains("rsx_runtime"));
    }

    #[test]
    fn budget_and_baseline_checks_flag_regressions() {
        let clean = summarize(vec![analyze_file(
            "a.rs",
            r#"fn a() { rsx! { <div class="flex" /> }; }"#,
            ClassMode::PERMISSIVE,
        )]);
        let regressed = summarize(vec![analyze_file(
            "a.rs",
            r#"fn a(c: &str) { rsx! { <div class={c}>{for x in xs { <div>{for y in ys { <span/> }}</div> }}</div> }; }"#,
            ClassMode::PERMISSIVE,
        )]);
        assert!(clean.compare_baseline(&clean).ok);
        let diff = regressed.compare_baseline(&clean);
        assert!(!diff.ok);
        assert!(diff.violations.iter().any(|v| v.contains("dynamic class")));
        assert!(diff.violations.iter().any(|v| v.contains("nested loop")));
    }
}
