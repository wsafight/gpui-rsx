---
title: Lint, format and expand
description: Check macros in CI without changing files. Use `fmt --write` only when you intend to update the source.
---

Check macros in CI without changing files. Use `fmt --write` only when you intend to update the source.

## Lint & Format in CI

```sh
cargo rsx lint --deny-warnings
cargo rsx lint --min-severity warning --json
cargo rsx fmt --check
cargo rsx fmt src/main.rs --write
```

- **Workspace-aware:** `lint` follows workspace members and reads each crate's `rsx.toml` and `tailwind-scale` feature (`--tailwind` overrides). Use `--quiet` / `-q` for errors only; `--deny-warnings` still fails if warnings are hidden by `--min-severity`.
- **Non-invasive formatting:** `fmt` rewrites balanced RSX macro bodies only and leaves surrounding Rust—and macro bodies containing comments—untouched.
- **Import aliases & recovery:** Direct macro aliases like `use gpui_rsx::{rsx as gpui_view, rsx_tw as tw};` preserve strictness and spacing scale in block scope (local `macro_rules!` shadowing is respected). Incomplete Rust files still expose balanced RSX macros to editor/lint tools while reporting `rsx/rust-syntax`.
- **Structured codes:** JSON and LSP diagnostics include stable codes such as `rsx/missing-loop-key`, `rsx/missing-required-attribute`, and `rsx/missing-component-prop`.

## Inspect Themes & Expansions

```sh
cargo rsx theme check --manifest-path demo/Cargo.toml
cargo rsx theme list --manifest-path demo/Cargo.toml --json
cargo rsx theme explain bg-primary --manifest-path demo/Cargo.toml
printf '<div class="flex gap-4" />' | cargo rsx expand -
```

`expand` prints the full Rust output (including inline dynamic helpers when shared runtime is disabled) and accepts `--strict` or `--tailwind`. For files containing multiple macros, use `preview --index N` or the editor's hover expansion.
