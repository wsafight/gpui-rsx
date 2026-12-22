//! `cargo rsx stories` subcommand: launches a native GPUI component workbench binary
//! with theme, state, and width preset environment variables.
use super::{Options, metadata};
use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;

fn detect_stories_bin(meta: &Value) -> Option<String> {
    let members = meta["workspace_members"].as_array()?;
    for pkg in meta["packages"].as_array()? {
        if !members.iter().any(|id| id == &pkg["id"]) {
            continue;
        }
        let Some(targets) = pkg["targets"].as_array() else {
            continue;
        };
        for target in targets {
            let is_bin = target["kind"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|k| k == "bin"));
            if is_bin
                && let Some(name) = target["name"].as_str()
                && name == "stories"
            {
                return Some(name.to_owned());
            }
        }
    }
    None
}

pub(super) fn run(opt: &Options) -> Result<i32, String> {
    let meta = metadata(opt, true)?;
    let target = opt
        .path
        .as_deref()
        .and_then(Path::to_str)
        .map(str::to_owned)
        .or_else(|| detect_stories_bin(&meta));

    let mut cargo_args = vec!["run".to_owned()];
    if let Some(manifest) = &opt.manifest {
        cargo_args.push("--manifest-path".to_owned());
        cargo_args.push(manifest.display().to_string());
    }
    if opt.offline {
        cargo_args.push("--offline".to_owned());
    }
    if let Some(features) = &opt.features {
        cargo_args.push("--features".to_owned());
        cargo_args.push(features.clone());
    }
    if let Some(bin) = &target {
        cargo_args.push("--bin".to_owned());
        cargo_args.push(bin.clone());
    }

    let theme = opt.story_theme.as_deref().unwrap_or("dark");
    let state = opt.story_state.as_deref().unwrap_or("default");
    let width = opt.story_width.unwrap_or(1040);

    let ok = target.is_some();
    let payload = json!({
        "ok": ok,
        "bin": target,
        "command": "cargo",
        "args": cargo_args,
        "env": {
            "RSX_STORY_THEME": theme,
            "RSX_STORY_STATE": state,
            "RSX_STORY_WIDTH": width.to_string(),
        },
    });

    if opt.check {
        if opt.json {
            println!("{payload}");
        } else if let Some(bin) = &target {
            println!(
                "stories workbench ready: bin `{bin}` (theme={theme}, state={state}, width={width}px)"
            );
        } else {
            eprintln!(
                "no `stories` binary target found; pass a target name (`cargo rsx stories <bin>`) or add `src/bin/stories.rs`"
            );
        }
        return Ok(i32::from(!ok));
    }

    if !ok {
        return Err(
            "no `stories` binary target found; pass a target name (`cargo rsx stories <bin>`) or add `src/bin/stories.rs`"
                .into(),
        );
    }

    let cargo_bin = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(&cargo_bin)
        .args(&cargo_args)
        .env("RSX_STORY_THEME", theme)
        .env("RSX_STORY_STATE", state)
        .env("RSX_STORY_WIDTH", width.to_string())
        .status()
        .map_err(|e| format!("failed to launch stories workbench: {e}"))?;
    Ok(status.code().unwrap_or(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_stories_binary_from_cargo_metadata() {
        let meta = json!({
            "workspace_members": ["demo#0.1.0"],
            "packages": [{
                "id": "demo#0.1.0",
                "targets": [
                    { "name": "counter", "kind": ["bin"] },
                    { "name": "stories", "kind": ["bin"] }
                ]
            }]
        });
        assert_eq!(detect_stories_bin(&meta).as_deref(), Some("stories"));
    }
}
