use super::{Options, is_stdin, mode, mode_path, source_files};
use gpui_rsx_tools::DiagnosticSeverity;
use serde_json::json;

pub(super) fn run(opt: &Options) -> Result<i32, String> {
    let mut reports = Vec::new();
    let mut failed = false;
    for entry in source_files(opt)? {
        let (path, source) = entry?;
        let mode = mode(opt, mode_path(&path))?;
        let diagnostics = if is_stdin(opt) && source.trim_start().starts_with('<') {
            gpui_rsx_tools::analyze_body(&source, mode)
        } else {
            gpui_rsx_tools::analyze_rust(&source, mode)
        };
        gpui_rsx_tools::release_span_memory();
        let lines = std::cell::OnceCell::new();
        for diagnostic in diagnostics {
            failed |= match diagnostic.severity {
                DiagnosticSeverity::Error => true,
                DiagnosticSeverity::Warning => opt.deny_warnings,
                // Information and any future, milder severities never fail a lint.
                _ => false,
            };
            let rank = |s| match s {
                DiagnosticSeverity::Error => 0,
                DiagnosticSeverity::Warning => 1,
                _ => 2,
            };
            let maximum = if opt.quiet {
                0
            } else {
                match opt.min_severity.as_deref() {
                    Some("error") => 0,
                    Some("warning") => 1,
                    _ => 2,
                }
            };
            if rank(diagnostic.severity) > maximum {
                continue;
            }
            let (line, column) = lines
                .get_or_init(|| gpui_rsx_tools::LineIndex::new(&source))
                .scalar_position(&source, diagnostic.start);
            let (line, column) = (line + 1, column + 1);
            if !opt.json {
                println!(
                    "{}:{line}:{column}: {}: {}",
                    path.display(),
                    diagnostic.severity,
                    diagnostic.message
                );
            }
            reports.push(
                json!({"file": path, "line": line, "column": column, "diagnostic": diagnostic}),
            );
        }
    }
    if opt.json {
        println!("{}", json!({"ok": !failed, "diagnostics": reports}));
    }
    Ok(i32::from(failed))
}
