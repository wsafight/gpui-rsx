---
title: Reducing render work
description: Track allocations, redundant notifications and repeated ID generation in the render loop.
---

Track allocations, redundant notifications and repeated ID generation in the render loop.

## Avoid Render-Loop Allocation

Renders can run often. Keep per-render allocation intentional:

```rust
rsx! {
    <ul>
        {for item in &self.items {
            <li>{item.name.as_str()}</li>
        }}
    </ul>
}
```

Avoid cloning large strings or building repeated formatted class names inside loops unless the value is genuinely needed.

Small `format!` calls for visible text are normal:

```rust
rsx! {
    <span>{format!("Count: {}", self.count)}</span>
}
```

For repeated labels, prefer borrowed strings or precomputed display text.

## Batch State Notifications

State updates should usually trigger one render notification:

```rust
onClick={cx.listener(|view, _, _window, cx| {
    view.count += 1;
    view.last_update = Instant::now();
    view.recompute_summary();
    cx.notify();
})}
```

Avoid calling `cx.notify()` after each individual field assignment.

## Understand ID and Key Cost

Auto IDs are generated only for elements that need GPUI stateful identity. Common triggers include
`onClick`, `onHover`, `onDrag`, `onAuxClick`, `onA11yAction`, `active`, `activeClass`,
`groupActive`, `tooltip`, `hoverableTooltip`, `tooltipShowDelay`, `focusable`, `role`, `aria*`,
`trackScroll`, `overflowScroll`, `overflowXScroll`, `overflowYScroll`, and static
`overflow-scroll` class variants.

`hover`, `hoverClass`, `focus`, `focusClass`, `group`, `groupHover`, and `scrollbarWidth` are
style-refinement paths and do not trigger auto ID injection by themselves.

Plain layout elements do not become stateful just because they have `key={...}`:

```rust
rsx! {
    <div key={task.id} class="flex items-center">
        {task.title.as_str()}
    </div>
}
```

The `key` above is ignored because the element does not need an ID. Add `key` in loops when the repeated element is stateful:

```rust
rsx! {
    <button key={task.id} onClick={handler}>
        {task.title.as_str()}
    </button>
}
```

Literal keys use `concat!`. Concrete dynamic integer values up to 64 bits (including
`usize` / `isize`) use GPUI's `(&'static str, u64)` ID without formatting or allocating a
string. Other `Display` values retain the formatted-string fallback, including `u128` /
`i128` to avoid truncation. Borrowed integer references and generic `T: Display` values may
also use that fallback. The expression is borrowed and evaluated once, so a String key is
not moved. Prefer an owned integer value such as `key={task.id}` for large stateful lists.

## Keep RSX Blocks Scannable

Large macro inputs increase compile-time work and make compiler errors harder to localize. Split views around real UI concepts:

```rust
fn render_sidebar(&self) -> impl IntoElement {
    rsx! {
        <aside class="flex flex-col w-[280px] min-w-[280px] border-r border-gray-200">
            {self.render_sidebar_header()}
            {self.render_project_list()}
        </aside>
    }
}
```

This is primarily a maintainability move, but it also keeps incremental edits smaller.
