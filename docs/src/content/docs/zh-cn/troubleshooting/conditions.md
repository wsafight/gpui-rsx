---
title: 条件属性
description: 核对 `when` 和 `whenSome` 的元组，以及 `whenClass` 的字符串字面量。
---

核对 `when` 和 `whenSome` 的元组，以及 `whenClass` 的字符串字面量。

## `when`、`whenSome` 或 `whenClass` 的 Tuple 形状错误

这些属性都需要恰好两个 tuple 值：

```rust
rsx! {
    <div when={(active, |el| el.bg(rgb(0x3b82f6)))} />
    <div whenSome={(width, |el, w| el.w(px(w)))} />
    <div whenClass={(active, "bg-blue-500 text-white")} />
}
```

## `whenClass` 必须使用字符串字面量

下面写法无效：

```rust
let classes = "bg-blue-500";
rsx! {
    <div whenClass={(active, classes)} />
}
```

动态样式请使用 `when`，或把字面量直接写在 `whenClass` 中。

## `whenClass` 拒绝有状态 Class

`overflow-scroll`、`overflow-x-scroll`、`overflow-y-scroll` 需要 ID 语义。请使用 `when` 明确调用 GPUI 方法：

```rust
rsx! {
    <div when={(scrollable, |el| el.overflow_scroll())} />
}
```
