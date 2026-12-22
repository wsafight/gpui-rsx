//! Command help uses the same option allowlist as argument validation.
pub(super) fn print(command: &str, operation: Option<&str>) -> Result<(), String> {
    if command == "theme" {
        let operation = operation
            .filter(|s| {
                matches!(
                    *s,
                    "check" | "list" | "explain" | "references" | "unused" | "audit"
                )
            })
            .unwrap_or("<check|list|explain|references|unused|audit>");
        println!(
            "cargo rsx theme {operation} {}[--manifest-path PATH] [--json] [--offline]\nInspect rsx.toml tokens without compiling GPUI.",
            if matches!(operation, "explain" | "references") {
                "TARGET "
            } else {
                ""
            }
        );
        return Ok(());
    }
    if command == "refactor" {
        println!(
            "cargo rsx refactor <references COMPONENT | rename-component OLD NEW | rename-prop COMPONENT OLD NEW | rename-token OLD NEW> [--manifest-path PATH] [--write] [--json] [--offline]\nFind component references and safely rename components, props or theme tokens."
        );
        return Ok(());
    }
    if command == "visual" {
        println!(
            "cargo rsx visual <compare BASELINE ACTUAL [--diff-output PATH] [--tolerance N] [--spec PATH] [--json] | approve ACTUAL BASELINE [--spec PATH] [--json]>\nCompare component screenshots against baselines and approve updates."
        );
        return Ok(());
    }
    if command == "lsp" {
        println!(
            "cargo rsx lsp\nRun the RSX language server over stdio. Formatting is opt-in through initializationOptions.formatting."
        );
        return Ok(());
    }
    let allowed =
        super::allowed_options(command).ok_or_else(|| format!("unknown command {command}"))?;
    println!("cargo rsx {command} [path|-] [options]");
    for &option in allowed {
        let help = match option {
            "--manifest-path" => "PATH  Select Cargo.toml",
            "--output" => "PATH  Write the result to a file",
            "--json" => "Emit structured JSON",
            "--strict" => "Treat unsupported static classes as errors",
            "--tailwind" => "Use Tailwind's 4px scale; convert emits rsx_tw!",
            "--deny-warnings" => "Fail on warnings even if output is filtered",
            "--min-severity" => {
                "error|warning|information  Filter diagnostics (default: information)"
            }
            "--quiet" => "Show only errors (alias: -q)",
            "--check" if command == "dev" => "Run hot-reload preflight without launching dx",
            "--check" if command == "perf" => {
                "Fail if static metrics exceed the budget or baseline"
            }
            "--check" if command == "stories" => {
                "Validate the stories target and env without launching"
            }
            "--check" => "Fail if formatting or migration would change files",
            "--write" => "Apply formatting or migration to files",
            "--diff" => "Show a unified diff without writing files",
            "--fix" => "Apply safe automatic fixes for unambiguous diagnostics",
            "--dry-run" => "Preview safe fixes as a unified diff without writing files",
            "--a11y" => "Enable optional accessibility and static contrast checks",
            "--watch" => "Refresh the preview when source files change",
            "--port" => "N  Preview HTTP port (default: 9230)",
            "--index" => "N  Select the macro to preview (default: 0)",
            "--offline" => "Run Cargo metadata without network access",
            "--hot-reload" => "Check GPUI hot-reload features, dx availability and macro names",
            "--features" => "FEATURES  Resolve application Cargo features for doctor/stories",
            "--baseline" if command == "dev" => {
                "PATH  Previous source revision for hot-reload state compatibility check"
            }
            "--baseline" => "PATH  Baseline PerfReport or PerfBudget JSON for `perf --check`",
            "--runtime" => "PATH  Runtime snapshot JSON from a native GPUI window for `inspect`",
            "--theme" => "light|dark  Initial theme for `stories` workbench",
            "--state" => "default|loading|disabled|error  Initial state for `stories` workbench",
            "--width" => "N  Initial stage width preset (px) for `stories` workbench",
            _ => "",
        };
        println!("  {option} {help}");
    }
    if command == "lint" {
        println!(
            "Stdin accepts a Rust file or a standalone RSX body. Filtering never changes the exit status."
        );
    }
    Ok(())
}
