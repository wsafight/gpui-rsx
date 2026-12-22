//! `cargo rsx refactor` subcommand: find component references and safely rename
//! components, props, or theme tokens across the workspace with diff preview and atomic writeback.
use super::{Options, config::resolve_theme, diff, sources, writeback};
use gpui_rsx_tools::components::ComponentIndex;
use gpui_rsx_tools::refactor::{
    RefactorPlan, find_component_references, rename_component, rename_prop, rename_theme_token,
};
use serde_json::json;
use std::path::PathBuf;

pub(super) fn run(args: &[String]) -> Result<i32, String> {
    let operation = args.first().map(String::as_str).unwrap_or("help");
    if matches!(operation, "--help" | "-h" | "help") {
        println!(
            "cargo rsx refactor <references COMPONENT | rename-component OLD NEW | rename-prop COMPONENT OLD NEW | rename-token OLD NEW> [--manifest-path PATH] [--write] [--json] [--offline]"
        );
        return Ok(0);
    }
    if !matches!(
        operation,
        "references" | "rename-component" | "rename-prop" | "rename-token"
    ) {
        return Err(format!(
            "unknown refactor command {operation}; expected references, rename-component, rename-prop or rename-token"
        ));
    }
    let mut opt = Options::default();
    let mut positional: Vec<String> = Vec::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--manifest-path" => {
                i += 1;
                opt.manifest = Some(
                    args.get(i)
                        .ok_or("--manifest-path requires a value")?
                        .into(),
                );
            }
            "--write" => opt.write = true,
            "--json" => opt.json = true,
            "--offline" => opt.offline = true,
            flag if flag.starts_with('-') => return Err(format!("unknown option {flag}")),
            value => positional.push(value.to_owned()),
        }
        i += 1;
    }

    let files = sources(&opt)?;
    let mut index = ComponentIndex::new();
    for (path, source) in &files {
        index.update_file(path.clone(), source);
    }

    match operation {
        "references" => {
            if positional.len() != 1 {
                return Err("refactor references requires <COMPONENT>".into());
            }
            let (target_path, target_name) = resolve_unique_component(&index, &positional[0])?;
            let refs = find_component_references(&index, &files, &target_path, &target_name)?;
            if opt.json {
                println!(
                    "{}",
                    json!({
                        "ok": true,
                        "component": target_name,
                        "file": target_path,
                        "references": refs,
                    })
                );
            } else {
                for loc in &refs {
                    let (line, col) = files
                        .iter()
                        .find(|(p, _)| p == &loc.path)
                        .map(|(_, s)| {
                            let (l, c) =
                                gpui_rsx_tools::LineIndex::new(s).scalar_position(s, loc.start);
                            (l + 1, c + 1)
                        })
                        .unwrap_or((1, 1));
                    println!("{}:{line}:{col}: {:?}", loc.path.display(), loc.kind);
                }
            }
            Ok(0)
        }
        "rename-component" => {
            if positional.len() != 2 {
                return Err("refactor rename-component requires <OLD> <NEW>".into());
            }
            let (target_path, target_name) = resolve_unique_component(&index, &positional[0])?;
            let plan =
                rename_component(&index, &files, &target_path, &target_name, &positional[1])?;
            apply_plan(&opt, &files, &plan)
        }
        "rename-prop" => {
            if positional.len() != 3 {
                return Err("refactor rename-prop requires <COMPONENT> <OLD> <NEW>".into());
            }
            let (target_path, target_name) = resolve_unique_component(&index, &positional[0])?;
            let plan = rename_prop(
                &index,
                &files,
                &target_path,
                &target_name,
                &positional[1],
                &positional[2],
            )?;
            apply_plan(&opt, &files, &plan)
        }
        "rename-token" => {
            if positional.len() != 2 {
                return Err("refactor rename-token requires <OLD> <NEW>".into());
            }
            let theme = resolve_theme(opt.manifest.as_deref(), None)?.ok_or("no rsx.toml found")?;
            let theme_path = theme
                .path()
                .ok_or("theme has no backing rsx.toml path")?
                .to_path_buf();
            let theme_source = std::fs::read_to_string(&theme_path)
                .map_err(|e| format!("{}: {e}", theme_path.display()))?;
            let plan = rename_theme_token(
                &theme,
                &theme_path,
                &theme_source,
                &files,
                &positional[0],
                &positional[1],
            )?;
            let mut all_files = files;
            all_files.push((theme_path, theme_source));
            apply_plan(&opt, &all_files, &plan)
        }
        _ => unreachable!(),
    }
}

fn resolve_unique_component(
    index: &ComponentIndex,
    name: &str,
) -> Result<(PathBuf, String), String> {
    let matches = index.find_by_name(name);
    match matches.as_slice() {
        [] => Err(format!("component `{name}` not found in workspace")),
        [(path, comp)] => Ok(((*path).to_path_buf(), comp.name.clone())),
        many => {
            let list = many
                .iter()
                .map(|(p, c)| format!("{} ({})", c.name, p.display()))
                .collect::<Vec<_>>()
                .join(", ");
            Err(format!(
                "ambiguous component `{name}` matches multiple definitions: {list}; refusing to refactor"
            ))
        }
    }
}

fn apply_plan(
    opt: &Options,
    files: &[(PathBuf, String)],
    plan: &RefactorPlan,
) -> Result<i32, String> {
    let mut rewritten = Vec::new();
    for (path, original) in files {
        if !plan.edits.contains_key(path) {
            continue;
        }
        let updated = plan.apply_to(path, original)?;
        if updated != *original {
            if opt.write && path.extension().and_then(|s| s.to_str()) == Some("rs") {
                gpui_rsx_tools::format::validate_rewrite(&updated)
                    .map_err(|e| format!("{}: invalid rewrite: {e}", path.display()))?;
            }
            rewritten.push((path.clone(), original.clone(), updated));
        }
    }
    if opt.write {
        if !rewritten.is_empty() {
            writeback::commit(&rewritten)?;
        }
        if opt.json {
            println!(
                "{}",
                json!({
                    "ok": true,
                    "written": true,
                    "files": rewritten.iter().map(|(p, _, _)| p).collect::<Vec<_>>(),
                    "warnings": plan.warnings,
                })
            );
        } else {
            eprintln!("updated {} file(s)", rewritten.len());
        }
    } else if opt.json {
        let diffs: Vec<_> = rewritten
            .iter()
            .map(|(p, old, new)| json!({"file": p, "diff": diff::unified(p, old, new)}))
            .collect();
        println!(
            "{}",
            json!({
                "ok": true,
                "written": false,
                "files": diffs,
                "warnings": plan.warnings,
            })
        );
    } else {
        for (path, old, new) in &rewritten {
            print!("{}", diff::unified(path, old, new));
        }
        for warning in &plan.warnings {
            eprintln!("warning: {warning}");
        }
    }
    Ok(0)
}
