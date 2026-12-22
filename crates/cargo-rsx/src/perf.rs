//! `cargo rsx perf` subcommand: static call-site report for dynamic classes, repeated
//! inline helpers and nested loop collections.
use super::{Options, mode, mode_path, source_files};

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
    if opt.json {
        let out = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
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
    }
    Ok(0)
}
