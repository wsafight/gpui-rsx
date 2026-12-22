---
title: Dependency conflicts
description: Inspect the dependency tree for multiple GPUI versions and check the Rust toolchain.
---

Inspect the dependency tree for multiple GPUI versions and check the Rust toolchain.

## Duplicate GPUI Crates

If `gpui-component` types do not match your application types, inspect the dependency tree:

```bash
cargo tree --manifest-path demo/Cargo.toml --locked -i gpui
```

Use the single Kit dependency shown in [Compatibility](/gpui-rsx/compatibility/) and import components through `gpui::component`. In this repository, `cargo xtask check-gpui` validates the matching snapshot and shared engine types.

## Demo Check Fails After Updating Dependencies

Run:

```bash
cargo check --manifest-path demo/Cargo.toml --bins --locked
```

If `--locked` fails because the lockfile needs changes, decide whether the GPUI target revision should intentionally move. Do not update the lockfile casually for application compatibility checks.

## `E0658` `trim_prefix_suffix` in `gpui-pre-macros`

```text
error[E0658]: use of unstable library feature `trim_prefix_suffix`
```

Kit 1.1.0 still re-exports `gpui-pre-macros`. Use the demo’s pinned Rust 1.100.1. If glob imports make the derive ambiguous, use `#[derive(gpui::IntoElement)]`.
