---
title: Class 诊断
description: 排查未知 class、无效的颜色和长度，以及不支持的状态样式。
---

排查未知 class、无效的颜色和长度，以及不支持的状态样式。

## Strict 模式下静态 class 不支持

`rsx_strict!` 会拒绝未知静态 class：

```rust
rsx_strict! {
    <div class="md:flex" />
}
```

改用受支持的 class、直接 GPUI 方法、`when`，或在确实希望忽略未知 class 时使用 `rsx_permissive!`。

## 任意长度无效

任意长度 class 必须使用受支持单位和有限值：

```rust
// 正确
rsx! { <div class="w-[280px] max-w-[37.5%] gap-[14px]" /> }
```

尺寸支持 `px`、`rem`、百分比和分数。间距支持 `px`、`rem` 等确定长度；百分比间距会被拒绝。

## 任意颜色无效

使用受支持的 hex、RGB 或 RGBA 形式：

```rust
rsx! {
    <div class="bg-[#ff0000] text-[rgb(15,23,42)] border-[rgba(15,23,42,0.35)]" />
}
```

RGBA alpha 必须在 `0.0..=1.0` 范围内。

## 动态 Class 被忽略

动态 class 使用运行时 matcher。permissive 模式下，不支持的 token 会被忽略；debug 构建里同一调用点只警告一次。

如果某个动态样式必须生效，优先改成：

```rust
rsx! {
    <div
        class="flex"
        w={px(width)}
        whenClass={(active, "bg-blue-500 text-white")}
    />
}
```

需要在运行时遇到未知 token 直接失败时，使用 `rsx_strict!`。

## 状态 Class 属性使用了动态值

`hoverClass`、`focusClass` 和 `activeClass` 是编译期 helper，只接受字符串字面量：

```rust
// 错误
let classes = "bg-blue-600";
rsx! { <button hoverClass={classes} /> }

// 正确
rsx! { <button hoverClass="bg-blue-600" /> }
```

如果 refinement 需要 Rust 逻辑，直接使用 `hover`、`focus` 或 `active`：

```rust
rsx! {
    <button hover={|style| style.bg(rgb(0x2563eb))} />
}
```

## 状态 Class 包含元素级 Class

状态 class 属性接收的是 GPUI `StyleRefinement`，因此 `overflow-scroll` 或
`debug-outline` 这类元素级 class 不能放进去：

```rust
// 错误
rsx! { <button activeClass="overflow-scroll" /> }
```

始终启用的元素行为放在主 `class`：

```rust
rsx! {
    <button
        class="overflow-scroll"
        activeClass="opacity-75"
    />
}
```

需要条件启用元素级行为时，提供显式 `id`，再通过 `when` 调用 GPUI：

```rust
rsx! {
    <button
        id="results"
        when={(is_scrollable, |el| el.overflow_scroll())}
        activeClass="opacity-75"
    />
}
```
