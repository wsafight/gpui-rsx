---
title: Migrating styles
description: Keep pixel sizes stable when switching to the Tailwind scale, then review state variants and component props.
---

Keep pixel sizes stable when switching to the Tailwind scale, then review state variants and component props.

## Spacing scale, state variants and components

Numeric spacing/sizing remains in pixels by default: `gap-4` is 4px. To use
Tailwind units (4px per unit), choose `rsx_tw!`, enable the `tailwind-scale` Cargo
feature, or put the following in an `rsx.toml` next to your crate's `Cargo.toml`:

```toml
[options]
spacing-scale = "tailwind"
```

| Class | Default | Tailwind scale |
| --- | --- | --- |
| `gap-4` | 4px | 16px |
| `p-2.5` | 2.5px | 10px |
| `w-64` | 64px | 256px |
| `gap-[14px]` | 14px | 14px |

To preserve an existing layout when switching, replace numeric values with explicit
pixels (`gap-4` → `gap-[4px]`) or divide by four (`gap-4` → `gap-1`). Check static
literals, conditional branches and dynamic strings. Typed attributes (`gap={px(4.0)}`),
fractions, arbitrary values, colors, opacity and GPUI presets (`rounded-md`, `border-2`)
are unchanged. Prefer crate-local `rsx.toml` in libraries because Cargo features unify
across the dependency graph.

If your theme uses numeric spacing keys, review the preview before using `--write`.
The 0.15.0 CLI can rewrite a token as a number or turn a number into a token reference.

**Unreleased:** `cargo rsx migrate` reads the theme for each file before changing the scale.
For example, with `4 = "30px"` in `[spacing]`, `p-4` and `hover:p-4` keep their
theme reference, while `gap-16` becomes `gap-[16px]` to avoid resolving to 30px.
Review the preview, rerun with `--write`, then switch the scale. Tools embedding
the migrator can pass the resolved `ClassMode` to `format::migrate_rust_with_mode`.

Static class literals now accept `hover:`, `focus:`, `focus-visible:`, `active:`,
`group-hover:` and `group-active:` (including named groups). Stateful variants inject
IDs; supply stable keys or explicit unique IDs in loops. Responsive and `dark:` variants emit warnings in
permissive mode and errors in strict mode. Dynamic class strings can use [static theme tokens](/gpui-rsx/guides/theming/),
but not state variants or tokens defined with `{ expr = "..." }`.
`onUnknownClass={|class: &str| ...}` handles unsupported dynamic classes
without the strict mode's default panic; `dynamic-class-report` collects debug reports
until process exit.

`#[component]` generates a props builder for named structs. Plain fields are required;
`#[prop(default)]` and `#[prop(default = expr)]` are optional. A `#[children]` field
collects children. Third-party constructors continue to work with `base={...}`.

Theme tokens in `rsx.toml` support `[colors]`, `[radius]` and `[spacing]`. Use
`[options] preset = "gpui-component"` for semantic colors; import the theme extension
trait and keep `cx` in scope. Tokens with `{ expr = "cx.theme().colors.background" }` read the
current theme during rendering. Literal hex tokens remain fixed colors.

[Preview a spacing migration with the CLI](/gpui-rsx/tooling/convert/)
