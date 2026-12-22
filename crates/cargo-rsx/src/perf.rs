//! `cargo rsx perf` subcommand: static call-site report for dynamic classes, repeated
//! inline helpers and nested loop collections, with optional `--check` budget verification.
use super::{Options, mode, mode_path, source_files};
use gpui_rsx_tools::perf::{PerfBudget, PerfCheckResult, PerfReport};
use serde_json::json;

pub(super) fn run(opt: &Options) -> Result<i32, String> {
    let mut files = Vec::new();
    for entry in source_files(opt)? {
        let (path, source) = entry?;
        let mode = mode(opt, mode_path(&path))?;
        let metrics =
            gpui_rsx_tools::perf::analyze_file(&path.display().to_string(), &source, mode);
        gpui_rsx_tools::release_span_memory();
        if metrics.macro_calls > 0 {
            files.push(metrics);
        }
    }
    let report = gpui_rsx_tools::perf::summarize(files);
    let check_result: Option<PerfCheckResult> = if opt.check {
        Some(evaluate_check(&report, opt)?)
    } else {
        None
    };
    let failed = check_result.as_ref().is_some_and(|c| !c.ok);

    if opt.json {
        let payload = if let Some(check) = &check_result {
            json!({
                "ok": check.ok,
                "violations": check.violations,
                "report": report,
            })
        } else {
            serde_json::to_value(&report).map_err(|e| e.to_string())?
        };
        let out = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
        println!("{out}");
    } else {
        println!(
            "GPUI-RSX static performance report ({})",
            report.measurement_kind
        );
        println!(
            "Files with RSX: {} | Macro calls: {} | Dynamic class sites: {} | Inline helpers: {} | Loops: {} (nested: {})",
            report.total_files,
            report.total_macro_calls,
            report.total_dynamic_class_sites,
            report.total_inline_runtime_helpers,
            report.total_loop_collections,
            report.total_nested_loop_collections
        );
        for file in &report.files {
            if file.dynamic_class_sites > 0 || file.nested_loop_collections > 0 {
                println!(
                    "  {}: {} macro(s), {} dynamic class(es), {} inline helper(s), {} nested loop(s)",
                    file.file,
                    file.macro_calls,
                    file.dynamic_class_sites,
                    file.inline_runtime_helpers,
                    file.nested_loop_collections
                );
            }
        }
        for rec in &report.recommendations {
            println!("Recommendation: {rec}");
        }
        if let Some(check) = &check_result {
            if check.ok {
                println!("perf check: passed");
            } else {
                for violation in &check.violations {
                    eprintln!("perf budget violation: {violation}");
                }
            }
        }
    }
    Ok(i32::from(failed))
}

fn evaluate_check(report: &PerfReport, opt: &Options) -> Result<PerfCheckResult, String> {
    if let Some(baseline_path) = &opt.baseline {
        let content = std::fs::read_to_string(baseline_path)
            .map_err(|e| format!("{}: {e}", baseline_path.display()))?;
        if let Ok(baseline) = serde_json::from_str::<PerfReport>(&content) {
            return Ok(report.compare_baseline(&baseline));
        }
        let budget: PerfBudget = serde_json::from_str(&content).map_err(|e| {
            format!(
                "{}: expected PerfReport or PerfBudget JSON: {e}",
                baseline_path.display()
            )
        })?;
        return Ok(report.check_budget(&budget));
    }
    // Default CI hygiene budget when no baseline file is provided: no duplicated inline helpers
    // and no nested RSX loop collections.
    Ok(report.check_budget(&PerfBudget {
        max_dynamic_class_sites: None,
        max_inline_runtime_helpers: Some(1),
        max_nested_loop_collections: Some(0),
        max_macro_calls: None,
    }))
}
