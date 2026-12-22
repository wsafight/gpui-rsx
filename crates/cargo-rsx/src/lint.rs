use super::{Options, diff, is_stdin, mode, mode_path, source_files, writeback};
use gpui_rsx_tools::DiagnosticSeverity;
use serde_json::json;
use std::io::{self, BufWriter, Write};

pub(super) fn run(opt: &Options) -> Result<i32, String> {
    if opt.fix {
        return run_fix(opt);
    }
    let mut json_bytes: Vec<u8> = Vec::new();
    let mut json_count: usize = 0;
    let mut failed = false;
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let maximum = if opt.quiet {
        0
    } else {
        match opt.min_severity.as_deref() {
            Some("error") => 0,
            Some("warning") => 1,
            _ => 2,
        }
    };
    for entry in source_files(opt)? {
        let (path, source) = entry?;
        let mode = mode(opt, mode_path(&path))?;
        let mut diagnostics = if is_stdin(opt) && source.trim_start().starts_with('<') {
            let mut d = gpui_rsx_tools::analyze_body(&source, mode.clone());
            if opt.a11y {
                d.extend(gpui_rsx_tools::a11y::check_body(&source, mode));
            }
            d
        } else {
            let mut d = gpui_rsx_tools::analyze_rust_diagnostics(&source, mode.clone());
            if opt.a11y {
                d.extend(gpui_rsx_tools::a11y::check_rust(&source, mode));
            }
            d
        };
        if opt.a11y {
            diagnostics.sort_by_key(|d| (d.start, d.end));
        }
        gpui_rsx_tools::release_span_memory();
        let lines = std::cell::OnceCell::new();
        for diagnostic in diagnostics {
            failed |= match diagnostic.severity {
                DiagnosticSeverity::Error => true,
                DiagnosticSeverity::Warning => opt.deny_warnings,
                // Information and any future, milder severities never fail a lint.
                _ => false,
            };
            let rank = match diagnostic.severity {
                DiagnosticSeverity::Error => 0,
                DiagnosticSeverity::Warning => 1,
                _ => 2,
            };
            if rank > maximum {
                continue;
            }
            let (line, column) = lines
                .get_or_init(|| gpui_rsx_tools::LineIndex::new(&source))
                .scalar_position(&source, diagnostic.start);
            let (line, column) = (line + 1, column + 1);
            if opt.json {
                if json_count > 0 {
                    json_bytes.push(b',');
                }
                let entry = json!({
                    "file": path,
                    "line": line,
                    "column": column,
                    "diagnostic": diagnostic,
                });
                serde_json::to_writer(&mut json_bytes, &entry).map_err(|e| e.to_string())?;
                json_count += 1;
            } else {
                let _ = writeln!(
                    out,
                    "{}:{line}:{column}: {}: {}",
                    path.display(),
                    diagnostic.severity,
                    diagnostic.message
                );
            }
        }
    }
    if opt.json {
        let _ = out.write_all(b"{\"diagnostics\":[");
        let _ = out.write_all(&json_bytes);
        let _ = writeln!(out, "],\"ok\":{}}}", !failed);
    }
    let _ = out.flush();
    Ok(i32::from(failed))
}

fn run_fix(opt: &Options) -> Result<i32, String> {
    if !opt.dry_run && is_stdin(opt) {
        return Err("--fix without --dry-run cannot be used with stdin".into());
    }
    let mut rewritten = Vec::new();
    let mut total_fixes = 0usize;
    for entry in source_files(opt)? {
        let (path, source) = entry?;
        let mode = mode(opt, mode_path(&path))?;
        let (fixed, count) = gpui_rsx_tools::fix::apply_safe_fixes(&source, mode);
        gpui_rsx_tools::release_span_memory();
        if count > 0 && fixed != source {
            if !opt.dry_run {
                gpui_rsx_tools::format::validate_rewrite(&fixed)
                    .map_err(|e| format!("{}: invalid fix rewrite: {e}", path.display()))?;
            }
            total_fixes += count;
            rewritten.push((path, source, fixed));
        }
    }
    if opt.dry_run {
        if opt.json {
            let diffs: Vec<_> = rewritten
                .iter()
                .map(|(path, old, new)| {
                    json!({
                        "file": path,
                        "diff": diff::unified(path, old, new),
                    })
                })
                .collect();
            println!(
                "{}",
                json!({"ok": true, "dryRun": true, "fixes": total_fixes, "files": diffs})
            );
        } else {
            for (path, old, new) in &rewritten {
                print!("{}", diff::unified(path, old, new));
            }
        }
        return Ok(0);
    }
    if !rewritten.is_empty() {
        writeback::commit(&rewritten)?;
    }
    if opt.json {
        println!(
            "{}",
            json!({"ok": true, "dryRun": false, "fixes": total_fixes, "files": rewritten.iter().map(|(p, _, _)| p).collect::<Vec<_>>()})
        );
    } else {
        eprintln!(
            "applied {total_fixes} safe fix(es) across {} file(s)",
            rewritten.len()
        );
    }
    Ok(0)
}
