//! `cargo rsx inspect` subcommand: prints static GPUI call, style override order,
//! auto-ID trigger, `key` status and class handling path for each RSX element.
use super::{Options, is_stdin, mode, mode_path, source_files};
use serde_json::json;

pub(super) fn run(opt: &Options) -> Result<i32, String> {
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
