---
title: JSX conversion and preview
description: Convert a component, inspect its static layout, and review spacing changes before writing to disk.
---

Run these commands separately after [installing the CLI](/gpui-rsx/guides/tooling/). Converting a JSX file does not change your existing Rust files.

## Convert a component

```sh
cargo rsx convert component.tsx --tailwind
```

The SWC converter preserves simple identifiers and member access. Review the notes for JavaScript expressions, handlers and unsupported classes. `--tailwind` emits `rsx_tw! { ... }`.

## Preview a Rust file

```sh
cargo rsx preview src/main.rs --watch
```

Open `http://127.0.0.1:9230`. The preview reloads when `.rs` files or `rsx.toml` change. Like the [Playground](/gpui-rsx/playground/), it approximates static layout without executing Rust or checking types. Verify interactions in a native GPUI build.

## Migrate spacing once

Preview the changes before [switching scales](/gpui-rsx/migration/spacing/):

```sh
cargo rsx migrate src/main.rs
```

After reviewing the diff, run `cargo rsx migrate src/main.rs --write` **once**. This divides numeric spacing classes by four. It leaves `rsx_tw!`, explicit units and fractions untouched. Then enable `tailwind-scale` or set `[options] spacing-scale = "tailwind"`.
