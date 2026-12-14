---
title: Class diagnostics
description: Find unknown classes, invalid colors or lengths, and unsupported state styles.
---

Find unknown classes, invalid colors or lengths, and unsupported state styles.

## Unsupported Static Class in Strict Mode

`rsx_strict!` rejects unsupported static classes:

```rust
rsx_strict! {
    <div class="md:flex" />
}
```

Use a supported class, a direct GPUI method, `when`, or `rsx_permissive!` if ignoring unsupported classes is intentional.

## Invalid Arbitrary Length

Arbitrary length classes must use supported units and finite values:

```rust
// Correct
rsx! { <div class="w-[280px] max-w-[37.5%] gap-[14px]" /> }
```

Sizing supports `px`, `rem`, percentages, and fractions. Spacing supports definite lengths such as `px` and `rem`; percentage spacing is rejected.

## Invalid Arbitrary Color

Use supported hex, RGB, or RGBA forms:

```rust
rsx! {
    <div class="bg-[#ff0000] text-[rgb(15,23,42)] border-[rgba(15,23,42,0.35)]" />
}
```

RGBA alpha must be in the `0.0..=1.0` range.

## Dynamic Class Is Ignored

Dynamic classes use a runtime matcher. Unsupported tokens are ignored in permissive mode and warn once per call site in debug builds.

If a dynamic class must always be applied, prefer one of these:

```rust
rsx! {
    <div
        class="flex"
        w={px(width)}
        whenClass={(active, "bg-blue-500 text-white")}
    />
}
```

Use `rsx_strict!` to panic when an unsupported dynamic token is evaluated.

## State Class Attribute Uses a Dynamic Value

`hoverClass`, `focusClass`, and `activeClass` are compile-time helpers and only accept string literals:

```rust
// Wrong
let classes = "bg-blue-600";
rsx! { <button hoverClass={classes} /> }

// Correct
rsx! { <button hoverClass="bg-blue-600" /> }
```

Use `hover`, `focus`, or `active` directly when the refinement needs Rust logic:

```rust
rsx! {
    <button hover={|style| style.bg(rgb(0x2563eb))} />
}
```

## State Class Contains an Element-Level Class

State class attributes receive a GPUI `StyleRefinement`, so element-level classes such as
`overflow-scroll` or `debug-outline` cannot be applied there:

```rust
// Wrong
rsx! { <button activeClass="overflow-scroll" /> }
```

Put always-on element behavior on the main `class`:

```rust
rsx! {
    <button
        class="overflow-scroll"
        activeClass="opacity-75"
    />
}
```

For conditional element-level behavior, provide an explicit `id` and call GPUI through `when`:

```rust
rsx! {
    <button
        id="results"
        when={(is_scrollable, |el| el.overflow_scroll())}
        activeClass="opacity-75"
    />
}
```
