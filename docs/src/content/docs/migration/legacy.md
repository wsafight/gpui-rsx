---
title: Earlier migrations
description: These historical targets are for maintaining older apps. Do not copy their dependency pins into new projects.
---

These historical targets are for maintaining older apps. Do not copy their dependency pins into new projects.

## From 0.9 to 0.10

A root fragment that contains a `for` loop or `{...spread}` now expands to `Vec<AnyElement>`; previously it built a
`vec!` of iterators that did not compile with mixed children. Deprecating a component with
`#[deprecated]` now warns where the component is used, not inside its generated code.

`#[component]` props typed `Rc<dyn Fn...>` now take `impl Fn... + 'static`, matching
`Box<dyn Fn...>` props and GPUI's event setters, so `on_press={|_, _, _| ...}` infers its
arguments. Code that passed an existing `Rc` callback forwards it instead:

```rust
<Row on_select={{ let on_select = on_select.clone(); move |item, w, cx| on_select(item, w, cx) }} />
```

Auto IDs on component constructors and `base` expressions now require both
`InteractiveElement` and `Element`. Native element factories retain auto IDs; builders
such as gpui-component's `Button` and callback props named `on_click` keep their own setters.
Generic and opaque element types must expose the required bounds; see [IDs and Keys](/gpui-rsx/usage/ids/).

Permissive static CSS-only classes (`z-*`, `space-x-*`, `space-y-*`, `divide-*`,
`transition*`, `duration-*`, `ease-*`, `delay-*`, `animate-*`) now warn and are ignored
instead of being passed through to extension methods. If an extension implements these
methods, replace `class="z-10"` with the explicit flag `z_10`, or call it in `base={...}`.
Strict mode rejects these classes.

Breaking changes for `gpui-rsx-tools` integrations:

- `Diagnostic::severity` is a `DiagnosticSeverity` enum instead of a `String`. JSON output is
  unchanged (`"error"`, `"warning"`, `"information"`). Use `severity.as_str()` or
  `to_string()` where a string is needed, and add a fallback arm when matching, because the
  enum is `#[non_exhaustive]`.
- Whole-file analysis (`analyze_rust`, `analyze_rust_document`, `update_rust_document`) now
  includes RSX macros nested inside another macro's body. `macro_calls` still returns only
  top-level calls, whose ranges never overlap; use `nested_macro_calls` for every call and
  `call_at` to find the innermost call at an offset.
- `report_body` returns diagnostics, expansion and preview from one parse. `BodyReport` is
  `#[non_exhaustive]`, so read its fields instead of constructing it. Its expansion, like
  the new `expand_summary`, omits the dynamic class helper; `expand` still prints it in full.

The CLI rejects options a command does not use (for example `lint --port`) with exit
status 2, and `lint` checks explicitly named files whatever their extension. Tools detect
the `tailwind-scale` feature of `gpui-rsx` themselves, so `--tailwind` is no longer needed
for projects that enable it.

`RustAnalysis` also stores `components` and `class_tokens`. Construct it with
`RustAnalysis::default()` and field updates, or use `analyze_rust_document`, instead of
listing every field. Class token offsets remain UTF-8 bytes and classifications/colors
can be reused by hosts. `update_rust_document` requires the same mode as the previous
analysis; configuration changes must trigger a full analysis.

Dynamic integer keys now have GPUI's named-integer representation. Use an explicit `id`
if other code inspects or persists the old formatted representation. Keys still depend on
source location; this change does not promise identity across edits.

`convert(source)` keeps its pixel-body output. To preserve Tailwind values, set
`ConversionOptions::default().tailwind = true` and call `convert_with_options`; its `rsx`
field then contains a full `rsx_tw!` expression. WASM adds `analyze_with_theme` and
`convert_with_options` while retaining the original exports.

Conversion now preserves simple expressions such as `{items}` and `{item.title}` without
a manual-conversion diagnostic. It checks syntax only: review Rust types and ownership.
A collection used as children may need `{...items}` or `{for ...}`; preserving `{items}`
does not convert JavaScript rendering semantics into GPUI children. Calls, operators,
indexing, optional chaining and handlers still produce review diagnostics.

## From 0.8 to 0.9

Version 0.9 targets GPUI Kit 0.8.1 and keeps pixel spacing as the default.
Existing RSX syntax and generated IDs keep their behavior. Tool integrations should use
the `gpui-rsx-core` crate-root facade or `syntax` module, replace struct literals with
`ClassMode::builder()`, `Theme::builder()` and `MacroOptions::new().with_*()`, and clone
`ClassMode` when passing it more than once. Theme handles now use `Arc<Theme>`; syntax,
class outcome and token enums require a fallback match arm.

`gpui-rsx-tools` no longer enables SWC conversion by default. Libraries that call the
converter must opt in with `features = ["convert"]`; the CLI and WASM playground already
do so. Formatting, linting and preview work without SWC.

New `rsx.toml` sections are `text-size`, `line-height`, `opacity` and `shadow`. Opacity
uses a quoted fraction or percentage, such as `"0.6"` or `"60%"`; shadow values use
`{ expr = "..." }`. Duplicate keys and conflicting `text-size-*` classes now produce
configuration errors. `cargo rsx theme check/list/explain` supports `--json`, with
validation failures returning exit status 1 and usage errors returning 2.

The LSP advertises incremental sync (`change: 2`) and semantic tokens. Full replacements
are still accepted; range changes use UTF-16 positions and apply in order. Unchanged
macro bodies reuse their diagnostics. Dynamic classes within one RSX invocation share
one helper; expressions and unknown-class handlers remain local to each attribute.

## 0.5.x / crates.io GPUI 0.2.2 to 0.6.0 / Zed Git GPUI

GPUI-RSX `0.6.x` targets GPUI from the Zed repository, not the crates.io `gpui = "0.2.2"` package.

The Zed git dependency still reports the package version as `gpui v0.2.2`, but its API surface is different from the crates.io release. This matters for generated calls such as `flex_grow_1`, `flex_shrink_1`, alignment helpers, desktop sizing utilities, and the newer startup path.

## Replace Dependencies

Before:

```toml
[dependencies]
gpui = "0.2.2"
gpui-rsx = "0.5"
```

After:

```toml
[dependencies]
gpui = { git = "https://github.com/zed-industries/zed" }
gpui_platform = { git = "https://github.com/zed-industries/zed", features = ["font-kit", "runtime_shaders", "wayland", "x11"] }
gpui-rsx = "0.6"
```

Applications should commit `Cargo.lock` to pin the exact resolved Zed revision.

If your app also depends on `gpui-component`, keep direct `gpui` and `gpui_platform` dependencies on the same source and revision resolved by `gpui-component`. Mixing a bare Zed git dependency with another pinned `rev` can create duplicate GPUI crate instances and incompatible component types.

## Update Application Startup

Before:

```rust
Application::new().run(|cx: &mut App| {
    cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| MyView));
});
```

After:

```rust
use gpui_platform::application;

application().run(|cx: &mut App| {
    cx.open_window(WindowOptions::default(), |_, cx| {
        cx.new(|_| MyView)
    }).unwrap();
    cx.activate(true);
});
```

## Verify the Dependency Graph

For the historical Zed Git target, inspect the application dependency tree. The current demo uses Kit; see [the compatibility matrix](/gpui-rsx/compatibility/):

```bash
cargo check --manifest-path demo/Cargo.toml --bins --locked
cargo tree --manifest-path demo/Cargo.toml --locked -i gpui
cargo xtask check-gpui
```

If `cargo tree` shows `git+https://github.com/zed-industries/zed#...`, the project is using Zed git GPUI even if the displayed package version is `0.2.2`.
