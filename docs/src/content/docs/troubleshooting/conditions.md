---
title: Conditional attributes
description: Check the tuple passed to `when` or `whenSome` and the literal required by `whenClass`.
---

Check the tuple passed to `when` or `whenSome` and the literal required by `whenClass`.

## `when`, `whenSome`, or `whenClass` Tuple Shape

These attributes expect exactly two tuple values:

```rust
rsx! {
    <div when={(active, |el| el.bg(rgb(0x3b82f6)))} />
    <div whenSome={(width, |el, w| el.w(px(w)))} />
    <div whenClass={(active, "bg-blue-500 text-white")} />
}
```

## `whenClass` Requires a String Literal

This is invalid:

```rust
let classes = "bg-blue-500";
rsx! {
    <div whenClass={(active, classes)} />
}
```

Use `when` for dynamic styling, or put the literal directly in `whenClass`.

## `whenClass` Rejects Stateful Classes

`overflow-scroll`, `overflow-x-scroll`, and `overflow-y-scroll` need ID semantics. Use `when` with explicit GPUI calls:

```rust
rsx! {
    <div when={(scrollable, |el| el.overflow_scroll())} />
}
```
