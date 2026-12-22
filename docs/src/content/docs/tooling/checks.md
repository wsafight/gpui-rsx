---
title: Lint, format and expand
description: Check macros in CI without changing files. Use `fmt --write` only when you intend to update the source.
---

Check macros in CI without changing files. Use `fmt --write` only when you intend to update the source.

## Lint & Format in CI

```sh
cargo rsx lint --deny-warnings
cargo rsx lint --min-severity warning --a11y --json
cargo rsx lint --fix --dry-run
cargo rsx fmt --check
cargo rsx fmt src/main.rs --diff
cargo rsx fmt src/main.rs --write
```

- **Workspace-aware:** `lint` follows workspace members and reads each crate's `rsx.toml` and `tailwind-scale` feature (`--tailwind` overrides). Use `--quiet` / `-q` for errors only; `--deny-warnings` still fails if warnings are hidden by `--min-severity`. Pass `--a11y` to opt into static accessibility and contrast checks.
- **Diff preview & safe fixes:** `fmt --diff`, `migrate --diff`, and `lint --fix --dry-run` preview unified diffs without touching disk. `lint --fix` only rewrites unambiguous diagnostics (such as class typos or bare text) and preserves atomic per-file writeback.
- **Non-invasive formatting:** `fmt` rewrites balanced RSX macro bodies only and leaves surrounding Rust—and macro bodies containing comments—untouched.
- **Import aliases & recovery:** Direct macro aliases like `use gpui_rsx::{rsx as gpui_view, rsx_tw as tw};` preserve strictness and spacing scale in block scope (local `macro_rules!` shadowing is respected). Incomplete Rust files still expose balanced RSX macros to editor/lint tools while reporting `rsx/rust-syntax`.
- **Structured codes:** JSON and LSP diagnostics include stable codes such as `rsx/conflicting-attribute`, `rsx/missing-loop-key`, `rsx/missing-required-attribute`, and `rsx/missing-component-prop`.

## Inspect, Performance Budgets & Refactoring

```sh
cargo rsx inspect src/main.rs
cargo rsx perf --check --baseline perf-baseline.json --json
cargo rsx refactor references UserCard --manifest-path Cargo.toml
cargo rsx refactor rename-token brand accent --manifest-path Cargo.toml
cargo rsx stories --check --manifest-path demo/Cargo.toml --theme light --width 420
cargo rsx visual compare baselines/card.ppm actual/card.ppm --diff-output diff.png
```

- **Static Inspector & Perf:** `inspect` explains generated GPUI calls, static style override order, auto-ID triggers, `key` status, and class paths. `perf --check` verifies static dynamic-class and nested-loop budgets against defaults or a saved `--baseline` report.
- **Safe Workspace Refactoring:** `refactor` finds component references and previews or applies (`--write`) safe renames for components, props, and `rsx.toml` theme tokens while preserving explicit aliases and stopping on ambiguous symbols.
- **Stories & Visual Regression:** `stories` launches a native GPUI component workbench with theme, state, and width presets; `visual compare` / `approve` manages deterministic screenshot baselines and PNG diffs.

## Inspect Themes & Expansions

```sh
cargo rsx theme check --manifest-path demo/Cargo.toml
cargo rsx theme list --manifest-path demo/Cargo.toml --json
cargo rsx theme explain bg-primary --manifest-path demo/Cargo.toml
cargo rsx theme references brand --manifest-path Cargo.toml
cargo rsx theme unused --manifest-path Cargo.toml
cargo rsx theme audit --manifest-path Cargo.toml
printf '<div class="flex gap-4" />' | cargo rsx expand -
```

`expand` prints the full Rust output (including inline dynamic helpers when shared runtime is disabled) and accepts `--strict` or `--tailwind`. For files containing multiple macros, use `preview --index N` or the editor's hover expansion.
