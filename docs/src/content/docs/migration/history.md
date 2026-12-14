---
title: Upgrading from 0.10 to 0.14
description: These versions predate Kit 1.0. Use the compatibility matrix for new projects.
---

These versions predate Kit 1.0. Use the compatibility matrix for new projects.

## From 0.13 to 0.14

RSX syntax, generated code and MSRV floors (Rust 1.88 for macro/core; Rust 1.98 for CLI/tooling) are unchanged. This release moves the verified GPUI target.

- **GPUI Kit 0.13.0 / GPUI Pre 0.3.16**: Update the pin to `gpui = { package = "gpui-kit", version = "=0.13.0" }` and refresh `Cargo.lock`. Kit 0.13.0 needs Rust 1.100 or newer; see [Compatibility](/gpui-rsx/compatibility/#rust-version-for-applications).
- **Asynchronous `gpui::open_window`**: Kit 0.13.0 returns `Task<Result<(AnyWindowHandle, Entity<V>)>>`. Replace `.expect(...)` with `.detach_and_log_err(cx)`, or await the task in `cx.spawn` to handle the error. In tests, call `cx.run_until_parked()` before polling the task.
- **`gpui-rsx-core` consumers**: `GPUI_SOURCE_REV` / `GPUI_COMPONENT_REV` advance to `gpui-pre@0.3.16` / `gpui-component@0.13.0`.

## From 0.12 to 0.13

Existing RSX views, pixel/Tailwind spacing modes, and MSRV floors (Rust 1.88 for macro/core; Rust 1.98 for CLI/tooling) remain compatible.

## Target & API updates

- **GPUI Kit 0.10.0 / GPUI Pre 0.3.12**: Update your `Cargo.toml` pin to `gpui = { package = "gpui-kit", version = "=0.10.0" }` and refresh `Cargo.lock`. In Kit 0.10.0, `Input` backspace deletes full Unicode grapheme clusters rather than individual codepoints.
- **`gpui-rsx-core` AST consumers**: `gpui_rsx_core::syntax::RsxElement` adds `pub args: Option<Vec<syn::Expr>>` for `<Tag(...)>` constructor arguments, and `GPUI_SOURCE_REV` / `GPUI_COMPONENT_REV` advance to `gpui-pre@0.3.12` / `gpui-component@0.10.0`. Add `args: None` to manual struct literals or `..` when destructuring.
- **Dynamic `class` runtime contract**: Generated runtime class helpers now mutate a `gpui::StyleRefinement` and call `.refine_style(&__rsx_style)` instead of rebuilding the element via boxed closures. Any element using runtime `class={expr}` must implement `gpui::Styled` (all GPUI elements and `#[component]` builders with `#[style] style: StyleRefinement` do).

## Recommended ergonomic upgrades (optional)

- Replace `<Button base={Button::new("save")} ... />` with `<Button("save") ... />` where constructors follow `Type::new(...)` (keep `base={expr}` for preconfigured builder values).
- Replace multi-branch string variables with compile-time `class={["flex", active && "bg-blue-500", if open { "p-4" }]}` arrays.
- Use `#[slot]`, `#[style] style: StyleRefinement`, and `#[children] child: Option<AnyElement>` in `#[component]` definitions instead of ad-hoc wrapper props.
- Use `<uniform_list count={rows.len()} render={...} />` directly in RSX for virtualized lists, and `cargo rsx dev [--check]` to preflight and launch Dioxus hot-patching.

## From 0.11 to 0.12

Existing RSX markup and pixel/Tailwind spacing modes are unchanged. Macro/core still require Rust 1.88; CLI/tooling require Rust 1.98.

`gpui-rsx-tools::Diagnostic` adds `code: Option<String>`. Add `code: None` to existing struct literals, and use `..` when destructuring if the code is not needed. Old JSON without `code` still deserializes; uncategorized diagnostics omit it when serialized. JSON compatibility does not make this Rust source change patch-compatible, so this release is 0.12.0 rather than 0.11.1.

Direct macro imports such as `use gpui_rsx::rsx as view` retain their original spacing mode in tooling. Balanced macros can still be analyzed while surrounding Rust is incomplete, but formatting and migration refuse to write lexically damaged files. Local `macro_rules!` definitions shadow unqualified calls; crate aliases and re-exports are not full Rust name resolution.

The 0.12 demo targeted Kit 0.9.0 / GPUI Pre 0.3.11. Its large incident queue is virtualized, and native profiling is opt-in. New hot-reload diagnostics and probes do not establish that every Dioxus/Kit hot-patch configuration works; see the [development reload workflow](/gpui-rsx/performance/reload/#measure-development-reloads) for the tested configuration and limits.

## From 0.10 to 0.11

Existing markup can keep its current syntax. The main changes are negative spacing, configurable GPUI paths, and optional state-update helpers.

- Negative classes such as `-mt-4` and `-ml-[8px]` now resolve in static and dynamic classes. Numeric spacing still defaults to pixels. GPUI clamps negative widths, heights, and maximum sizes to zero and ignores negative minimum sizes; static uses of these size classes produce a warning.
- Set `[options] gpui-path = "your_alias"` in `rsx.toml` if your GPUI dependency has a different crate name. The setting also applies to components, IDs, listener/update helpers, and the default shared runtime. The demo keeps the `gpui` alias for Kit.
- `rsx_listener!(cx, handler)` preserves the native callback signature and leaves notification to the handler. `rsx_listener!(cx, notify, handler)` notifies after the handler returns normally. Remove the matching manual `cx.notify()` when using `notify`.
- `rsx_update!(view, cx, update)` runs a synchronous update and notifies after normal return. Use it with the listener form that leaves notification to the handler to avoid notifying twice.

The [counter demo](/gpui-rsx/examples/demos/) shows both notification styles. The [development reload workflow](/gpui-rsx/performance/reload/#measure-development-reloads) rebuilds and restarts the application; each restart resets state.

Tool integrations should also check that sibling diagnostics are handled independently. Static negative-size warnings remain warnings in strict mode.

[Continue to the current release](/gpui-rsx/guides/migration/)
