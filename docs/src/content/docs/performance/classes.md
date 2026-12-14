---
title: Class expansion and runtime matching
description: Find out which classes become builder calls and when to share a dynamic matcher across the crate.
---

Find out which classes become builder calls and when to share a dynamic matcher across the crate.

## Prefer Static Class Strings

Use literal `class` values for stable UI structure:

```rust
rsx! {
    <div class="flex flex-col gap-4 p-4 bg-white border border-gray-200 rounded-md" />
}
```

Literal classes have no runtime parser cost. They also give strict mode the most useful compile-time diagnostics.

## Keep Conditional Classes Compile-Time

`if` and `match` expressions directly inside `class={...}` can be optimized when every branch is a string literal:

```rust
rsx! {
    <div class={if active { "bg-blue-500 text-white" } else { "bg-gray-100 text-gray-900" }} />
}

rsx! {
    <div class={match state {
        State::Ready => "border-green-500",
        State::Error => "border-red-500",
        _ => "border-gray-300",
    }} />
}
```

This optimization applies to the expression passed to `class`. If you assign the result to a variable first, the macro sees a runtime expression and uses the dynamic matcher.

## Static edges of format templates

`class={format!("p-{} bg-red-500", n)}` expands `bg-red-500` at compile time and parses
only the dynamic portion at runtime. The original `format!` still runs once, including
named arguments and formatting specifications; this optimization does not remove its String
allocation. Complete static tokens before the first dynamic token and after the last are
eligible. Static tokens between dynamic tokens remain in the runtime string because values
can contain spaces. Class application order and expression side effects are preserved.

## Use Dynamic Classes Sparingly

Dynamic classes are useful when the class string is genuinely assembled at runtime:

```rust
let class_name = format!("w-[{}px] bg-{}", width, tone);

rsx! {
    <div class={class_name} />
}
```

That path generates a runtime matcher over the class tokens. It supports common layout, spacing, sizing, colors, opacity, typography, borders, arbitrary lengths, and arbitrary colors, but it is still work done during rendering.

Prefer direct GPUI attributes when values are already Rust expressions:

```rust
rsx! {
    <aside class="flex flex-col min-w-0" w={px(self.sidebar_width)} />
}
```

Prefer `when` or `whenClass` for small state variants:

```rust
rsx! {
    <button
        class="px-3 py-2 rounded-md"
        whenClass={(selected, "bg-blue-500 text-white")}
        whenClass={(!selected, "bg-gray-100 text-gray-900")}
    >
        {label.as_str()}
    </button>
}
```

## Share the Dynamic Class Runtime

By default, each macro invocation with a dynamic class generates its own matcher.
For projects with many such call sites, generate the matcher once at the crate root:

```rust title="src/lib.rs"
gpui_rsx::rsx_runtime!();
```

Enable it for the package:

```toml title="rsx.toml"
[options]
dynamic-runtime = "rsx_runtime"
```

The generated public module contains `px` and `tailwind` helpers. Both operate on
GPUI's `StyleRefinement`, so different element types share the same compiled code.
`rsx!` and `rsx_tw!` choose the appropriate helper. Existing styles and per-element
`onUnknownClass` callbacks are preserved, and strict mode still rejects unknown
dynamic classes at runtime. Static `rsx.toml` tokens (`[colors]` hex values, `[radius]`,
`[spacing]`, `[text-size]`, `[line-height]`, `[opacity]`) are included in the shared
matcher; state variants and render-time `cx` expression tokens still require static strings.
This setting reduces compilation work; dynamic strings are still parsed during rendering.

Library code uses `crate::rsx_runtime`; integration tests, examples and binaries in
the same package automatically use the library's module, including a custom `[lib].name`.
In a package with only binaries, put `rsx_runtime!()` at each target's crate root,
including integration tests and examples that use dynamic classes. An explicit
`dynamic-runtime = "crate::rsx_runtime"` always selects the current target, and
`"::my_library::rsx_runtime"` can select an existing module directly.
If GPUI is renamed, pass its import path: `gpui_rsx::rsx_runtime!(my_gpui);`.

This optimization is optional in 0.10. Without `dynamic-runtime`, generated code
keeps the existing behavior. Lint and LSP information diagnostics suggest the option
when they encounter dynamic classes without a configured shared runtime.

A local macOS ARM64 / Rust 1.99.1 comparison used 50 public functions, each with
one `class={classes}` attribute, against this repository's GPUI stub. Dependencies
were built first, incremental compilation was disabled, and only the application
source was touched before each measurement (one run per command):

| Workload | Inline helper | Shared runtime |
| --- | --- | --- |
| `cargo check` | 2.180 s | 0.259 s |
| Debug build | 4.112 s | 0.386 s |
| Release build | 12.841 s | 0.885 s |
| Debug `.rlib` | 11.86 MB | 2.06 MB |

This isolates generated-code compilation costs. Real application cold builds also
compile GPUI and other dependencies, so the relative whole-build gain will differ.
