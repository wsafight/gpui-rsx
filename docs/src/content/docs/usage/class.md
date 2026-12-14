---
title: Class Handling
description: Choose between static, conditional and dynamic classes.
---

The `class` attribute maps Tailwind-like utility tokens to native GPUI builder methods. Whenever possible, keep classes as static string literals or literal conditional arrays so expansion happens **entirely at compile time**.

## Three Ways to Write `class`

| Form | Example | When expanded | Best for |
| --- | --- | --- | --- |
| **Static literal** | `class="flex items-center gap-4 p-4"` | Compile time (zero cost) | Stable layout, colors, state variants, `rsx.toml` tokens |
| **Conditional literal array / branch** | `class={["flex", active && "bg-blue-500"]}` | Compile time (zero cost) | Toggling styles based on Rust booleans or enums |
| **Dynamic runtime expression** | `class={format!("w-[{}px]", width)}` | Runtime (`StyleRefinement` matcher) | Values computed externally as strings at runtime |

:::tip[Already have a Rust number or color?]
Don't format it into a class string—pass it as a direct GPUI attribute (`w={px(width)}`, `bg={cx.theme().colors.background}`). It skips runtime parsing completely.
:::

## Static Classes

Static string literals expand directly into GPUI method calls:

```rust
rsx! {
    <div class="flex items-center gap-2 px-4 py-2 rounded-md" />
}
// Expands to:
// div().flex().items_center().gap(px(2.0)).px(px(4.0)).py(px(2.0)).rounded_md()
```

### Permissive vs. Strict Mode

- **Permissive (`rsx!`, `rsx_permissive!`):** Unsupported static classes emit compile-time warnings (with typo suggestions where possible). Unknown identifier-like classes warn and pass through as GPUI methods—except CSS-only families (`z-*`, `space-x-*`, `space-y-*`, `divide-*`, `transition*`, `duration-*`, `ease-*`, `delay-*`, `animate-*`), which always warn and are ignored. Invalid arbitrary values (e.g. `w-[oops]`) remain compile errors.
- **Strict (`rsx_strict!`):** Every unsupported static class is a compile-time error. For third-party extension methods like `h_flex`, use an explicit flag attribute (`<div h_flex />`) or `base={...}`.

## Compile-Time Conditional Classes

`if`, `match`, and `clsx`-style arrays whose leaves are string literals are **compiled into direct builder branches**—no runtime string parser is emitted:

```rust
rsx! {
    <div class={[
        "flex items-center p-2 rounded-md",
        if active { "bg-blue-500 text-white" } else { "bg-gray-100 text-gray-900" },
        disabled && "opacity-50",
        selected.then_some("border-1 border-blue-600"),
        (compact, "gap-2"),
    ]} />
}
```

> **Watch out:** Assigning the expression to a `let cls = ...;` variable first turns it into a runtime dynamic class string. Keep the conditional directly inside `class={...}` to retain compile-time expansion.

[State variants](/gpui-rsx/usage/state-classes/) · [Utility families and spacing](/gpui-rsx/usage/utilities/)

## Dynamic Classes

When a class string is constructed at runtime (`class={row_class}`), GPUI-RSX generates a compact `StyleRefinement` matcher:

```rust
let class_name = format!("w-[{}px] bg-{}", width, tone);
rsx! { <div class={class_name} /> }
```

- **Permissive mode:** Unknown dynamic tokens are ignored; debug builds log each unknown token once per call site (or aggregated at exit with the `dynamic-class-report` feature).
- **Strict mode:** Unknown dynamic tokens panic unless you supply `onUnknownClass={|class: &str| ...}`.

### Static vs. Dynamic Capability Matrix

| Capability | Static class | Dynamic class |
| --- | --- | --- |
| Layout & alignment | Supported | Supported subset |
| Numeric spacing & sizing | Supported | Supported |
| Arbitrary lengths (`w-[280px]`, `max-w-[40%]`) | Supported | Supported |
| Fractions (`w-6/24`, `w-1/2`) | Supported | Supported |
| Full Tailwind color palette + hex / RGB / RGBA | Supported | Supported |
| Static `rsx.toml` tokens (`[colors]` hex, `[radius]`, `[spacing]`, `[opacity]`) | Supported | Supported |
| Render-time `rsx.toml` `{ expr = "cx..." }` tokens | Supported | Not supported |
| Static stateful scroll classes (`overflow-y-scroll`) | Supported (auto ID) | Not supported |
| State variants (`hover:`, `focus:`, `active:`, `group-*`) | Supported | Not supported |
| Responsive / `dark:` prefixes | Warning / strict error | Debug report / strict panic |

## Macro Entry Points

Choose error policy and spacing scale independently:

| Macro | Error policy | Spacing scale |
| --- | --- | --- |
| `rsx!` | Permissive | Pixel (or `rsx.toml` / feature default) |
| `rsx_strict!` | Strict compile errors | Pixel (or `rsx.toml` / feature default) |
| `rsx_permissive!` | Explicitly permissive | Pixel (or `rsx.toml` / feature default) |
| `rsx_tw!` | Permissive | Tailwind 4px scale |
| `rsx_expand!` | Debug string preview (no type check) | Pixel (or `rsx.toml` / feature default) |

Combine strict checking with Tailwind scale by using `rsx_strict!` together with `tailwind-scale` or `[options] spacing-scale = "tailwind"`.

For render-loop tips and shared runtime measurements, see the [Performance Guide](/gpui-rsx/guides/performance/).
