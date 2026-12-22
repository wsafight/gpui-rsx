mod config;
mod dev;
mod diff;
mod doctor;
mod help;
mod hot_reload;
mod inspect;
mod lint;
mod lsp;
mod perf;
mod preview;
mod refactor;
mod stories;
mod theme;
mod visual;
mod writeback;

use gpui_rsx_core::{ClassMode, SpacingScale};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    io::{self, Read},
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Default)]
struct Options {
    manifest: Option<PathBuf>,
    path: Option<PathBuf>,
    output: Option<PathBuf>,
    json: bool,
    strict: bool,
    tailwind: bool,
    deny_warnings: bool,
    min_severity: Option<String>,
    quiet: bool,
    check: bool,
    write: bool,
    diff: bool,
    fix: bool,
    dry_run: bool,
    a11y: bool,
    watch: bool,
    offline: bool,
    hot_reload: bool,
    features: Option<String>,
    baseline: Option<PathBuf>,
    story_theme: Option<String>,
    story_state: Option<String>,
    story_width: Option<u32>,
    index: usize,
    port: u16,
}

impl Options {
    fn mode_options(&self) -> config::ModeOptions<'_> {
        config::ModeOptions {
            strict: self.strict,
            tailwind: self.tailwind,
            manifest: self.manifest.as_deref(),
            offline: self.offline,
        }
    }
}

fn main() {
    match run() {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("cargo-rsx: {error}");
            std::process::exit(2);
        }
    }
}

fn run() -> Result<i32, String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "rsx") {
        args.remove(0);
    }
    let command = args
        .first()
        .map(String::as_str)
        .unwrap_or("help")
        .to_owned();
    if matches!(command.as_str(), "help" | "--help" | "-h") {
        println!(
            "cargo rsx <dev|doctor|lint|fmt|migrate|inspect|perf|refactor|stories|visual|convert|expand|preview|theme|lsp> [path] [options]\n\
  dev          Run hot-reload preflight checks and launch `dx serve --hot-patch`\n\
  doctor       Check resolved GPUI identities and Kit/component compatibility\n\
  lint         Diagnose RSX macros throughout the Cargo workspace\n\
  fmt          Format RSX macros; prints a file unless --write, --check or --diff\n\
  migrate      Convert px numeric classes to Tailwind units (dry run by default)\n\
  inspect      Explain GPUI calls, style overrides, auto-ID and class paths\n\
  perf         Report static dynamic class call sites, nested loops and budget checks\n\
  refactor     Find component references and safely rename components, props or tokens\n\
  stories      Launch a native GPUI component workbench with theme, state and width presets\n\
  visual       Compare component screenshots against baselines and approve updates\n\
  convert      Convert JSX/TSX to RSX; unsupported behavior gets placeholders\n\
  expand       Expand a standalone RSX body to Rust\n\
  preview      Preview static layout (file or Cargo project; --index selects macro)\n\
  theme        Check, list, explain, audit or find references for rsx.toml tokens\n\
  lsp          Run the language server over stdio\n\n\
Options: --manifest-path PATH --json --strict --tailwind --deny-warnings\n\
         --check --write --diff --fix --dry-run --a11y --baseline PATH --output PATH\n\
         --watch --port N --index N --offline\n\
         lint: --min-severity error|warning|information --quiet --fix --dry-run --a11y\n\
         stories: --theme light|dark --state default|loading|disabled|error --width N\n\
         doctor: --hot-reload --features FEATURES\n\
Migration: enable tailwind-scale or set spacing-scale=\"tailwind\" after migrating.\n\
Formatting preserves surrounding Rust and leaves commented macro bodies unchanged."
        );
        return Ok(0);
    }
    if matches!(command.as_str(), "--version" | "-V") {
        println!("cargo-rsx {}", env!("CARGO_PKG_VERSION"));
        return Ok(0);
    }
    if args.iter().skip(1).any(|a| a == "--help" || a == "-h") {
        help::print(&command, args.get(1).map(String::as_str))?;
        return Ok(0);
    }
    if command == "theme" {
        return theme::run(&args[1..]);
    }
    if command == "refactor" {
        return refactor::run(&args[1..]);
    }
    if command == "visual" {
        return visual::run(&args[1..]);
    }
    if command == "lsp" {
        if args.len() > 1 {
            return Err("lsp takes no command-line options; run cargo rsx lsp --help".into());
        }
        return lsp::run().map(|()| 0);
    }
    let mut opt = Options {
        port: 9230,
        ..Options::default()
    };
    let mut flags = Vec::new();
    let mut i = 1;
    while i < args.len() {
        let arg = &args[i];
        if arg.starts_with("--") {
            flags.push(arg.clone());
        }
        let mut value = || {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{arg} requires a value"))
        };
        match arg.as_str() {
            "--manifest-path" => opt.manifest = Some(value()?.into()),
            "--output" => opt.output = Some(value()?.into()),
            "--index" => opt.index = value()?.parse().map_err(|_| "invalid --index")?,
            "--port" => opt.port = value()?.parse().map_err(|_| "invalid --port")?,
            "--json" => opt.json = true,
            "--strict" => opt.strict = true,
            "--tailwind" => opt.tailwind = true,
            "--deny-warnings" => opt.deny_warnings = true,
            "--min-severity" => {
                let level = value()?;
                if !matches!(level.as_str(), "error" | "warning" | "information") {
                    return Err("--min-severity expects error, warning or information".into());
                }
                opt.min_severity = Some(level);
            }
            "--quiet" | "-q" => {
                opt.quiet = true;
                if arg == "-q" {
                    flags.push("--quiet".into());
                }
            }
            "--check" => opt.check = true,
            "--write" => opt.write = true,
            "--diff" => opt.diff = true,
            "--fix" => opt.fix = true,
            "--dry-run" => opt.dry_run = true,
            "--a11y" => opt.a11y = true,
            "--watch" => opt.watch = true,
            "--offline" => opt.offline = true,
            "--hot-reload" => opt.hot_reload = true,
            "--features" => opt.features = Some(value()?),
            "--baseline" => opt.baseline = Some(value()?.into()),
            "--theme" => opt.story_theme = Some(value()?),
            "--state" => opt.story_state = Some(value()?),
            "--width" => opt.story_width = Some(value()?.parse().map_err(|_| "invalid --width")?),
            "-" => opt.path = Some(PathBuf::from("-")),
            flag if flag.starts_with('-') => return Err(format!("unknown option {flag}")),
            _ if opt.path.is_none() => opt.path = Some(arg.into()),
            _ => return Err(format!("unexpected argument {arg}")),
        }
        i += 1;
    }
    if let Some(allowed) = allowed_options(&command)
        && let Some(flag) = flags.iter().find(|flag| !allowed.contains(&flag.as_str()))
    {
        return Err(format!("{flag} does not apply to `cargo rsx {command}`"));
    }
    if opt.write && opt.check {
        return Err("--write and --check are mutually exclusive".into());
    }
    if opt.write && opt.diff {
        return Err("--write and --diff are mutually exclusive".into());
    }
    if opt.dry_run && !opt.fix {
        return Err("--dry-run requires --fix".into());
    }
    match command.as_str() {
        "doctor" => {
            let metadata = metadata(&opt, false)?;
            let mut report = doctor::inspect(&metadata);
            if opt.hot_reload {
                let dx_binary = std::env::var_os("RSX_DX").unwrap_or_else(|| "dx".into());
                let dx = Command::new(&dx_binary)
                    .arg("--version")
                    .output()
                    .ok()
                    .filter(|output| output.status.success())
                    .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned());
                let hot_patch = Command::new(&dx_binary)
                    .args(["serve", "--help"])
                    .output()
                    .ok()
                    .is_some_and(|output| {
                        output.status.success()
                            && String::from_utf8_lossy(&output.stdout).contains("--hot-patch")
                    });
                let hot_reload = hot_reload::inspect(
                    &metadata,
                    &sources(&opt)?,
                    dx.as_deref().map(|version| (version, hot_patch)),
                );
                if hot_reload["ok"] != true {
                    report["ok"] = Value::Bool(false);
                }
                report["hotReload"] = hot_reload;
            }
            if opt.json {
                println!("{report}");
            } else {
                for engine in report["engines"].as_array().unwrap() {
                    let field = |key: &str| engine[key].as_str().unwrap_or("unknown").to_owned();
                    println!(
                        "GPUI: {} {} ({})",
                        field("name"),
                        field("version"),
                        field("source")
                    );
                }
                for key in ["warnings", "errors"] {
                    for message in report[key].as_array().unwrap() {
                        println!("{key}: {}", message.as_str().unwrap());
                    }
                }
                if let Some(checks) = report["hotReload"]["checks"].as_array() {
                    for check in checks {
                        println!(
                            "{} [{}]: {}",
                            check["code"].as_str().unwrap(),
                            check["status"].as_str().unwrap(),
                            check["message"].as_str().unwrap()
                        );
                    }
                }
                println!(
                    "doctor: {}",
                    if report["ok"] == true {
                        "passed"
                    } else {
                        "failed"
                    }
                );
            }
            Ok(i32::from(report["ok"] != true))
        }
        "lint" => lint::run(&opt),
        "fmt" | "migrate" => rewrite(&opt, command == "migrate"),
        "inspect" => inspect::run(&opt),
        "perf" => perf::run(&opt),
        "stories" => stories::run(&opt),
        "expand" | "convert" => {
            let source = input(opt.path.as_deref())?;
            let result = if command == "expand" {
                gpui_rsx_tools::expand(
                    &source,
                    mode(&opt, opt.path.as_deref().and_then(mode_path))?,
                )?
            } else {
                serde_json::to_string_pretty(&gpui_rsx_tools::convert::convert_with_options(
                    &source,
                    {
                        let mut options = gpui_rsx_tools::convert::ConversionOptions::default();
                        options.tailwind = opt.tailwind;
                        options
                    },
                )?)
                .map_err(|e| e.to_string())?
            };
            output(&opt, &result)?;
            Ok(0)
        }
        "preview" => preview::run(&opt),
        "dev" => dev::run(&opt),
        _ => Err(format!("unknown command {command}; run cargo rsx --help")),
    }
}

/// Options each command reads; anything else would be silently ignored, so it is rejected.
fn allowed_options(command: &str) -> Option<&'static [&'static str]> {
    Some(match command {
        "dev" => &[
            "--manifest-path",
            "--json",
            "--offline",
            "--features",
            "--check",
        ],
        "doctor" => &[
            "--manifest-path",
            "--json",
            "--offline",
            "--hot-reload",
            "--features",
        ],
        "lint" => &[
            "--manifest-path",
            "--json",
            "--strict",
            "--tailwind",
            "--deny-warnings",
            "--min-severity",
            "--quiet",
            "--fix",
            "--dry-run",
            "--a11y",
            "--offline",
        ],
        "fmt" => &[
            "--manifest-path",
            "--check",
            "--write",
            "--diff",
            "--offline",
        ],
        "migrate" => &[
            "--manifest-path",
            "--check",
            "--write",
            "--diff",
            "--tailwind",
            "--offline",
        ],
        "inspect" => &[
            "--manifest-path",
            "--json",
            "--strict",
            "--tailwind",
            "--offline",
        ],
        "perf" => &[
            "--manifest-path",
            "--json",
            "--strict",
            "--tailwind",
            "--check",
            "--baseline",
            "--offline",
        ],
        "stories" => &[
            "--manifest-path",
            "--json",
            "--check",
            "--features",
            "--theme",
            "--state",
            "--width",
            "--offline",
        ],
        "expand" => &[
            "--manifest-path",
            "--strict",
            "--tailwind",
            "--output",
            "--offline",
        ],
        "convert" => &["--output", "--tailwind"],
        "preview" => &[
            "--manifest-path",
            "--strict",
            "--tailwind",
            "--watch",
            "--port",
            "--index",
            "--output",
            "--offline",
        ],
        _ => return None,
    })
}

fn metadata(opt: &Options, no_deps: bool) -> Result<Value, String> {
    let mut cmd = Command::new("cargo");
    cmd.args(["metadata", "--format-version", "1"]);
    if no_deps {
        cmd.arg("--no-deps");
    }
    if opt.offline {
        cmd.arg("--offline");
    }
    if let Some(features) = &opt.features {
        cmd.args(["--features", features]);
    }
    if let Some(path) = &opt.manifest {
        cmd.arg("--manifest-path").arg(path);
    }
    let result = cmd
        .output()
        .map_err(|e| format!("cannot run cargo metadata: {e}"))?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned());
    }
    serde_json::from_slice(&result.stdout).map_err(|e| e.to_string())
}

fn files(opt: &Options) -> Result<BTreeSet<PathBuf>, String> {
    fn collect(path: &Path, out: &mut BTreeSet<PathBuf>) -> Result<(), String> {
        let meta =
            std::fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if meta.file_type().is_symlink() {
            return Ok(());
        }
        if meta.is_file() {
            if path.extension().is_some_and(|s| s == "rs") {
                out.insert(path.into());
            }
        } else if meta.is_dir() {
            for entry in std::fs::read_dir(path).map_err(|e| e.to_string())? {
                let entry = entry.map_err(|e| e.to_string())?;
                if matches!(
                    entry.file_name().to_str(),
                    Some("target" | "node_modules" | ".git" | "dist")
                ) {
                    continue;
                }
                collect(&entry.path(), out)?;
            }
        }
        Ok(())
    }
    let mut out = BTreeSet::new();
    if let Some(path) = &opt.path {
        // A file named explicitly is checked whatever its extension; only directory walks
        // filter for `.rs`.
        if path.is_file() {
            out.insert(path.clone());
            return Ok(out);
        }
        collect(path, &mut out)?;
        return Ok(out);
    }
    let data = metadata(opt, true)?;
    for package in data["packages"]
        .as_array()
        .ok_or("missing Cargo packages")?
    {
        let manifest = Path::new(
            package["manifest_path"]
                .as_str()
                .ok_or("missing manifest path")?,
        );
        let root = manifest.parent().ok_or("manifest has no parent")?;
        for dir in ["src", "tests", "examples", "benches", "build.rs"] {
            let path = root.join(dir);
            if path.exists() {
                collect(&path, &mut out)?;
            }
        }
    }
    Ok(out)
}

fn mode(opt: &Options, path: Option<&Path>) -> Result<ClassMode, String> {
    config::mode(opt.mode_options(), path)
}

fn is_stdin(opt: &Options) -> bool {
    opt.path.as_deref() == Some(Path::new("-"))
}

fn sources(opt: &Options) -> Result<Vec<(PathBuf, String)>, String> {
    source_files(opt)?.collect()
}

fn source_files(
    opt: &Options,
) -> Result<impl Iterator<Item = Result<(PathBuf, String), String>>, String> {
    let paths = if is_stdin(opt) {
        BTreeSet::from([PathBuf::from("-")])
    } else {
        files(opt)?
    };
    Ok(paths.into_iter().map(|path| {
        let source = input(Some(&path))?;
        Ok((path, source))
    }))
}

/// The path to resolve `rsx.toml` from; stdin falls back to `--manifest-path`.
fn mode_path(path: &Path) -> Option<&Path> {
    (path != Path::new("-")).then_some(path)
}

fn rewrite(opt: &Options, migrate: bool) -> Result<i32, String> {
    if opt.write && is_stdin(opt) {
        return Err("--write cannot be used with stdin".into());
    }
    // Rewrite everything in memory first so an error never leaves the tree half-written.
    let mut rewritten = Vec::new();
    for entry in source_files(opt)? {
        let (path, source) = entry?;
        if opt.write {
            gpui_rsx_tools::format::validate_rewrite(&source)
                .map_err(|error| format!("{}: {error}", path.display()))?;
        } else if opt.check || migrate {
            gpui_rsx_tools::format::check_rust_tokens(&source)
                .map_err(|error| format!("{}: {error}", path.display()))?;
        }
        let result = if migrate {
            let mode = mode(opt, mode_path(&path))?;
            if mode.scale() == SpacingScale::Tailwind {
                return Err(format!(
                    "{} already uses Tailwind scale; refusing a second migration",
                    path.display()
                ));
            }
            gpui_rsx_tools::format::migrate_rust_with_mode(&source, &mode)
        } else {
            gpui_rsx_tools::format::rust(&source)
        }
        .map_err(|e| format!("{}: {e}", path.display()))?;
        if result != source {
            if opt.write {
                gpui_rsx_tools::format::validate_rewrite(&result)
                    .map_err(|error| format!("{}: invalid rewrite: {error}", path.display()))?;
            }
            rewritten.push((path, source, result));
        } else if is_stdin(opt) && !opt.check {
            // As a filter, stdin input is echoed even when already formatted.
            print!("{result}");
        }
    }
    let changed = !rewritten.is_empty();
    if opt.write {
        writeback::commit(&rewritten)?;
    } else {
        for (path, original, result) in rewritten {
            if opt.diff {
                print!("{}", diff::unified(&path, &original, &result));
            } else if opt.check {
                eprintln!("would change {}", path.display());
            } else if is_stdin(opt) {
                print!("{result}");
            } else {
                println!("// {}\n{result}", path.display());
            }
        }
    }
    if migrate {
        eprintln!(
            "After applying once, enable tailwind-scale or [options] spacing-scale = \"tailwind\". Dynamic class expressions require manual review."
        );
    }
    Ok(i32::from(opt.check && changed))
}

fn input(path: Option<&Path>) -> Result<String, String> {
    match path.filter(|p| *p != Path::new("-")) {
        Some(path) => std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display())),
        None => {
            let mut source = String::new();
            io::stdin()
                .read_to_string(&mut source)
                .map_err(|e| e.to_string())?;
            Ok(source)
        }
    }
}
fn output(opt: &Options, result: &str) -> Result<(), String> {
    if let Some(path) = &opt.output {
        std::fs::write(path, result).map_err(|e| e.to_string())?;
    } else {
        println!("{result}");
    }
    Ok(())
}
