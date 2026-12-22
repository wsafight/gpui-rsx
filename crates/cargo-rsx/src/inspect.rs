//! `cargo rsx inspect` subcommand: prints static GPUI call, style override order,
//! auto-ID trigger, `key` status and class handling path for each RSX element.
//! With `--runtime PATH`, correlates a live GPUI window snapshot with static RSX sources.
use super::{Options, is_stdin, mode, mode_path, source_files};
use serde_json::json;
use std::path::Path;

pub(super) fn run(opt: &Options) -> Result<i32, String> {
    if let Some(runtime_path) = &opt.runtime_snapshot {
        return run_runtime(opt, runtime_path);
    }
    run_static(opt)
}

fn run_runtime(opt: &Options, runtime_path: &Path) -> Result<i32, String> {
    let raw = std::fs::read_to_string(runtime_path).map_err(|e| {
        format!(
            "{}: cannot read runtime snapshot: {e}",
            runtime_path.display()
        )
    })?;
    let snapshot: gpui_rsx_tools::runtime_inspect::RuntimeSnapshotDocument =
        serde_json::from_str(&raw).map_err(|e| {
            format!(
                "{}: invalid runtime snapshot JSON: {e}",
                runtime_path.display()
            )
        })?;

    let mut files = Vec::new();
    let mut resolved_mode = None;
    for entry in source_files(opt)? {
        let (path, source) = entry?;
        if resolved_mode.is_none() {
            resolved_mode = Some(mode(opt, mode_path(&path))?);
        }
        files.push((path.display().to_string(), source));
    }
    let class_mode = resolved_mode.unwrap_or(gpui_rsx_core::ClassMode::PERMISSIVE);
    let report = gpui_rsx_tools::runtime_inspect::correlate(&snapshot, &files, class_mode);
    gpui_rsx_tools::release_span_memory();

    if opt.json {
        println!("{}", json!({ "ok": true, "report": report }));
        return Ok(0);
    }

    if let Some(window) = &report.window {
        println!("window: {window}");
    }
    if let Some([w, h]) = report.viewport {
        println!("viewport: {w}x{h}");
    }
    if let Some(selected) = &report.selected_id {
        println!("selected: {selected}");
    }
    for el in &report.elements {
        let marker = if el.selected { "*" } else { " " };
        println!("{marker} #{}", el.id);
        println!(
            "    [{}] layout: x={} y={} w={} h={}",
            el.provenance.layout,
            el.runtime.bounds.x,
            el.runtime.bounds.y,
            el.runtime.bounds.width,
            el.runtime.bounds.height
        );
        println!(
            "    [{}] state: visible={} disabled={} focused={:?} selected={:?}",
            el.provenance.state,
            el.runtime.state.visible,
            el.runtime.state.disabled,
            el.runtime.state.focused,
            el.runtime.state.selected
        );
        if !el.runtime.computed_style.is_empty() {
            let pairs: Vec<String> = el
                .runtime
                .computed_style
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect();
            println!(
                "    [{}] computed style: {}",
                el.provenance.computed_style,
                pairs.join(", ")
            );
        }
        if let Some(static_match) = &el.static_inferred {
            println!(
                "    [{}] source: {}:{}:{} <{}> -> {}",
                el.provenance.source_mapping,
                static_match.file,
                static_match.line,
                static_match.column,
                static_match.inspection.tag,
                static_match.inspection.gpui_call
            );
            for step in &static_match.inspection.styles {
                if let Some(prev) = &step.overrides {
                    println!(
                        "      static style [{}]: {} -> {} (overrides `{prev}`)",
                        step.source, step.class, step.gpui_call
                    );
                } else {
                    println!(
                        "      static style [{}]: {} -> {}",
                        step.source, step.class, step.gpui_call
                    );
                }
            }
        } else {
            println!("    [{}] source: (unmatched)", el.provenance.source_mapping);
        }
    }
    Ok(0)
}

fn run_static(opt: &Options) -> Result<i32, String> {
    let mut json_files = Vec::new();
    let mut had_error = false;
    for entry in source_files(opt)? {
        let (path, source) = entry?;
        let mode = mode(opt, mode_path(&path))?;
        let macros = if is_stdin(opt) && source.trim_start().starts_with('<') {
            vec![gpui_rsx_tools::inspect::inspect_body(&source, mode)]
        } else {
            gpui_rsx_tools::inspect::inspect_rust(&source, mode)
        };
        gpui_rsx_tools::release_span_memory();
        if macros.is_empty() {
            continue;
        }
        let lines = gpui_rsx_tools::LineIndex::new(&source);
        if opt.json {
            let mut macro_entries = Vec::new();
            for m in macros {
                if m.parse_error.is_some() {
                    had_error = true;
                }
                let (line, col) = lines.scalar_position(&source, m.start);
                macro_entries.push(json!({
                    "macro": m.macro_name,
                    "line": line + 1,
                    "column": col + 1,
                    "parseError": m.parse_error,
                    "elements": m.elements,
                }));
            }
            json_files.push(json!({
                "file": path,
                "macros": macro_entries,
            }));
        } else {
            for m in macros {
                let (line, col) = lines.scalar_position(&source, m.start);
                println!(
                    "{}:{}:{}: {}!",
                    path.display(),
                    line + 1,
                    col + 1,
                    m.macro_name
                );
                if let Some(err) = m.parse_error {
                    had_error = true;
                    println!("  parse error: {err}");
                    continue;
                }
                for el in m.elements {
                    let (el_line, el_col) = lines.scalar_position(&source, el.start);
                    println!("  <{}> ({}:{})", el.tag, el_line + 1, el_col + 1);
                    println!("    gpui:  {}", el.gpui_call);
                    println!("    id:    {}", el.id_status);
                    if !el.id_triggers.is_empty() {
                        println!("    id triggers: {}", el.id_triggers.join(", "));
                    }
                    if el.key_status != "none" {
                        println!("    key:   {}", el.key_status);
                    }
                    println!("    class: {}", el.class_path);
                    for step in &el.styles {
                        if let Some(prev) = &step.overrides {
                            println!(
                                "    style [{}]: {} -> {} (overrides `{prev}`)",
                                step.source, step.class, step.gpui_call
                            );
                        } else {
                            println!(
                                "    style [{}]: {} -> {}",
                                step.source, step.class, step.gpui_call
                            );
                        }
                    }
                    if !el.runtime_expressions.is_empty() {
                        println!(
                            "    runtime expressions: {}",
                            el.runtime_expressions.join(", ")
                        );
                    }
                }
            }
        }
    }
    if opt.json {
        println!("{}", json!({ "ok": !had_error, "files": json_files }));
    }
    Ok(i32::from(had_error))
}
