---
title: Performance
description: How GPUI-RSX code expands, where runtime work can appear, and how to keep renders cheap.
---

Static markup becomes GPUI builder calls at compile time. Runtime work comes from the expressions, collections, dynamic classes, and state updates around it. Measure those paths before changing a view for performance.

## What is slow?

- [Class expansion and runtime matching](/gpui-rsx/performance/classes/): Find out which classes become builder calls and when to share a dynamic matcher across the crate.
- [Reducing render work](/gpui-rsx/performance/render/): Track allocations, redundant notifications and repeated ID generation in the render loop.
- [Measuring build times](/gpui-rsx/performance/builds/): Separate an empty target build from a no-op rebuild and a rebuild after editing one view.
- [Macro and editor benchmarks](/gpui-rsx/performance/benchmarks/): These measurements cover isolated tasks on specific revisions. They do not predict a full application build.
- [Profiling a native list](/gpui-rsx/performance/native/): Measure how many rows the Incident Console builds while scrolling and selecting items.
- [Development reload times](/gpui-rsx/performance/reload/): Measure the time from a detected edit to the first render after a restart. The application loses its state on restart.

## Mental Model

Static RSX expands during macro execution:

```rust
rsx! {
    <div class="flex gap-4 bg-blue-500">
        {"Hello"}
    </div>
}
```

The generated expression is a GPUI builder chain, similar to:

```rust
div()
    .flex()
    .gap(px(4.0))
    .bg(rgb(0x3b82f6))
    .child("Hello")
```

Static tags, attributes, class strings, colors, and many layout utilities are resolved before your application runs.

## Inspect Generated Code

Use `rsx_expand!` to check whether a class path stayed static or went through the dynamic matcher:

```rust
let preview = gpui_rsx::rsx_expand! {
    <div class={if active { "flex gap-4" } else { "block" }} />
};
```

For full compiler validation, use `cargo check`.
