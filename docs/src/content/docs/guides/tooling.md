---
title: CLI & Editors
description: Install cargo-rsx, run diagnostics and formatting, convert JSX, inspect expansions, and connect VS Code or Zed.
---

`cargo-rsx` and the editor language server (`cargo rsx lsp`) share the macro's exact Rust parser, class catalog, and `rsx.toml` configuration. Install the CLI with Rust 1.98+ (the `gpui-rsx` macro/core library supports Rust 1.88+).

## Quick Command Reference

| Command | Purpose |
| --- | --- |
| `cargo rsx doctor` | Verify GPUI dependency graph, aliases, and hot-reload readiness |
| `cargo rsx dev` | Run hot-reload preflight and launch `dx serve --hot-patch` |
| `cargo rsx lint` | Check RSX macros across a workspace (`--deny-warnings`, `--fix`, `--dry-run`, `--a11y`, `--json`) |
| `cargo rsx fmt` | Format RSX macro bodies without touching surrounding Rust (`--check`, `--write`, `--diff`) |
| `cargo rsx inspect` | Explain GPUI calls, static style overrides, auto-ID triggers, `key`, and class paths |
| `cargo rsx perf` | Report static dynamic class call sites, nested loops, and check CI budgets (`--check`, `--baseline`) |
| `cargo rsx refactor` | Find component references and safely rename components, props, or theme tokens (`--write`) |
| `cargo rsx stories` | Launch a native GPUI component workbench (`--check`, `--theme`, `--state`, `--width`) |
| `cargo rsx visual` | Compare component screenshots against baselines (`compare`, `approve`) and emit PNG diffs |
| `cargo rsx theme` | Validate, list, explain, audit, and find references or unused `rsx.toml` tokens |
| `cargo rsx expand` | Print the generated Rust expansion for a standalone RSX body |
| `cargo rsx convert` | Convert JSX / TSX files into RSX plus manual review notes |
| `cargo rsx preview` | Serve a local live static layout preview at `http://127.0.0.1:9230` |
| `cargo rsx migrate` | Divide numeric spacing classes by 4 when adopting Tailwind scale (`--check`, `--write`, `--diff`) |
| `cargo rsx lsp` | Language server powering VS Code and Zed integrations |

## 1. Install & Diagnose

Run from the directory containing your application's `Cargo.toml`:

```sh
cargo install cargo-rsx --version 0.17.0 --locked
cargo rsx doctor --manifest-path Cargo.toml
```

`doctor` checks the resolved dependency graph, including aliases, Git dependencies and published packages. For the [verified Kit setup](/gpui-rsx/compatibility/), check that there is one `gpui 0.3.0` engine.

To check the hot-reload fixture, run this from the **GPUI-RSX repository root**:

```sh
cargo rsx dev --check --manifest-path tests/fixtures/hot-reload/Cargo.toml --features hotreload,kit
```

In your own project, run `cargo rsx dev my-bin` with the name of your binary.

`cargo rsx dev` auto-detects `hotreload` / `hot-reload` features when `--features` is omitted, checks `dx serve --hot-patch` support (override the binary via `RSX_DX`), and warns if macros named `rsx` might be intercepted by Dioxus CLI. See [hot-reload troubleshooting](/gpui-rsx/troubleshooting/hot-reload/#dx-serve---hot-patch-ignores-rsx-edits) for details.

## Workflows

- [Lint, format and inspect macro output](/gpui-rsx/tooling/checks/)
- [Convert JSX, preview a view and migrate spacing](/gpui-rsx/tooling/convert/)
- [Set up VS Code or Zed](/gpui-rsx/tooling/editors/)

For fast local native rebuild loops, see [Measure development reloads](/gpui-rsx/performance/reload/#measure-development-reloads).
