//! `cargo rsx visual` subcommand: compares component screenshots against baselines under
//! fixed platform/font/scale/window specs, writes PNG diff images, and supports human approval.
use gpui_rsx_tools::visual::{RgbaImage, VisualSpec, compare_images};
use serde_json::json;
use std::path::{Path, PathBuf};

pub(super) fn run(args: &[String]) -> Result<i32, String> {
    let operation = args.first().map(String::as_str).unwrap_or("help");
    if matches!(operation, "--help" | "-h" | "help") {
        println!(
            "cargo rsx visual <compare BASELINE ACTUAL [--diff-output PATH] [--tolerance N] [--spec PATH] [--json] | approve ACTUAL BASELINE [--spec PATH] [--json]>"
        );
        return Ok(0);
    }
    if !matches!(operation, "compare" | "approve") {
        return Err(format!(
            "unknown visual command {operation}; expected compare or approve"
        ));
    }
    let mut positional: Vec<PathBuf> = Vec::new();
    let mut diff_output: Option<PathBuf> = None;
    let mut spec_path: Option<PathBuf> = None;
    let mut tolerance: u8 = 0;
    let mut json_mode = false;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--diff-output" => {
                i += 1;
                diff_output = Some(args.get(i).ok_or("--diff-output requires a value")?.into());
            }
            "--spec" => {
                i += 1;
                spec_path = Some(args.get(i).ok_or("--spec requires a value")?.into());
            }
            "--tolerance" => {
                i += 1;
                tolerance = args
                    .get(i)
                    .ok_or("--tolerance requires a value")?
                    .parse()
                    .map_err(|_| "invalid --tolerance (expected 0..=255)")?;
            }
            "--json" => json_mode = true,
            flag if flag.starts_with('-') => return Err(format!("unknown option {flag}")),
            value => positional.push(PathBuf::from(value)),
        }
        i += 1;
    }

    match operation {
        "compare" => {
            if positional.len() != 2 {
                return Err("visual compare requires <BASELINE> <ACTUAL>".into());
            }
            let baseline_path = &positional[0];
            let actual_path = &positional[1];
            let baseline = RgbaImage::read_file(baseline_path)?;
            let actual = RgbaImage::read_file(actual_path)?;
            let (report, diff_img) = compare_images(&baseline, &actual, tolerance);
            let spec = load_or_default_spec(spec_path.as_deref())?;
            if let Some(out_path) = &diff_output {
                if let Some(parent) = out_path.parent()
                    && !parent.as_os_str().is_empty()
                {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                let bytes = if out_path.extension().and_then(|s| s.to_str()) == Some("ppm") {
                    diff_img.encode_ppm()
                } else {
                    diff_img.encode_png()
                };
                std::fs::write(out_path, bytes)
                    .map_err(|e| format!("{}: {e}", out_path.display()))?;
            }
            if json_mode {
                println!(
                    "{}",
                    json!({
                        "ok": report.matched,
                        "baseline": baseline_path,
                        "actual": actual_path,
                        "diffOutput": diff_output,
                        "tolerance": tolerance,
                        "spec": spec,
                        "report": report,
                    })
                );
            } else if report.matched {
                println!(
                    "visual regression passed: {} matches {} ({}x{})",
                    actual_path.display(),
                    baseline_path.display(),
                    report.width,
                    report.height
                );
            } else {
                eprintln!(
                    "visual regression detected: {} diff pixel(s) ({:.2}%, max delta {})",
                    report.diff_pixels,
                    report.diff_ratio * 100.0,
                    report.max_channel_delta
                );
                if let Some(mismatch) = &report.dimension_mismatch {
                    eprintln!("  {mismatch}");
                }
                if let Some(out_path) = &diff_output {
                    eprintln!("  diff image written to {}", out_path.display());
                }
            }
            Ok(i32::from(!report.matched))
        }
        "approve" => {
            if positional.len() != 2 {
                return Err("visual approve requires <ACTUAL> <BASELINE>".into());
            }
            let actual_path = &positional[0];
            let baseline_path = &positional[1];
            let actual = RgbaImage::read_file(actual_path)?;
            if let Some(parent) = baseline_path.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(baseline_path, actual.encode_ppm())
                .map_err(|e| format!("{}: {e}", baseline_path.display()))?;
            let spec = load_or_default_spec(spec_path.as_deref())?;
            let meta_path = baseline_path.with_extension("spec.json");
            let meta_json = serde_json::to_string_pretty(&spec).map_err(|e| e.to_string())?;
            std::fs::write(&meta_path, meta_json)
                .map_err(|e| format!("{}: {e}", meta_path.display()))?;
            if json_mode {
                println!(
                    "{}",
                    json!({
                        "ok": true,
                        "approved": true,
                        "baseline": baseline_path,
                        "specPath": meta_path,
                        "width": actual.width,
                        "height": actual.height,
                    })
                );
            } else {
                println!(
                    "approved visual baseline {} ({}x{}, spec: {})",
                    baseline_path.display(),
                    actual.width,
                    actual.height,
                    meta_path.display()
                );
            }
            Ok(0)
        }
        _ => unreachable!(),
    }
}

fn load_or_default_spec(path: Option<&Path>) -> Result<VisualSpec, String> {
    let Some(path) = path else {
        return Ok(VisualSpec::default());
    };
    let content = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&content).map_err(|e| format!("{}: {e}", path.display()))
}
