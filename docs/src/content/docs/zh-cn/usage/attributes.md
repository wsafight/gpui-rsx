---
title: 属性与别名
description: 无参方法写成标志属性，Rust 值用花括号包裹，多个参数用元组传入。
---

无参方法写成标志属性，Rust 值用花括号包裹，多个参数用元组传入。

## 属性

Flag 属性会生成无参方法：

```rust
rsx! { <div flex flex_col items_center /> }
```

Value 属性会生成单参方法：

```rust
rsx! {
    <div gap={px(16.0)} bg={rgb(0x3b82f6)} />
}
```

多参数 GPUI 方法使用 tuple 语法：

```rust
rsx! {
    <div onMouseDown={(MouseButton::Left, handler)} />
}
```

## 属性别名

常见 CamelCase alias 会映射到 GPUI 的 snake_case 方法：

| RSX 属性 | GPUI 方法 |
| --- | --- |
| `onClick` | `on_click` |
| `onKeyDown` | `on_key_down` |
| `onMouseDown` | `on_mouse_down` |
| `textColor` | `text_color` |
| `backgroundColor` | `bg` |
| `fontSize` | `text_size` |
| `minWidth` / `maxHeight` | `min_w` / `max_h` |
| `overflowScroll` | `overflow_scroll` |
| `trackScroll` | `track_scroll` |
| `accessibilityId` / `ariaDescription` | `accessibility_id` / `aria_description` |
| `ariaKeyShortcuts` / `ariaValue` | `aria_keyshortcuts` / `aria_value` |
| `ariaActiveDescendant` | `aria_active_descendant` |
| `a11ySyntheticChildren` | `a11y_synthetic_children` |
| `restrictScrollToAxis` | `restrict_scroll_to_axis` |
| `externalDragPayload` | `external_drag_payload` |
| `onMouseExit` / `onMousePressure` / `onPinch` | `on_mouse_exit` / `on_mouse_pressure` / `on_pinch` |
| `gridColsMinContent` / `gridRowsMaxContent` | `grid_cols_min_content` / `grid_rows_max_content` |

`externalDragPayload` 必须位于同一元素的 `onDrag` 之后，并使用相同的拖拽值类型，以符合
GPUI 的方法契约。宏会保留属性顺序，不会自动重排这两个调用。

`whiteSpace` 会被显式拒绝。可使用 `whitespace-nowrap` 等 class，或在 GPUI 可用时直接调用对应方法。

## 特殊属性

`visible={bool}` 会映射到 `.visible()` 或 `.invisible()`，且表达式只求值一次：

```rust
rsx! {
    <div visible={self.show_sidebar} />
}
```

`grayscale` 会映射为 `.grayscale(true)`：

```rust
rsx! {
    <img src={source} grayscale />
}
```

`styled` 会在用户属性前注入标签默认 class：

| 标签 | 默认 class |
| --- | --- |
| `h1` | `text-3xl font-bold` |
| `h2` | `text-2xl font-bold` |
| `h3` | `text-xl font-bold` |
| `h4` | `text-lg font-bold` |
| `h5` | `text-base font-bold` |
| `h6` | `text-sm font-bold` |
| `button`, `a` | `cursor-pointer` |
| `input`, `textarea` | `px-2 py-1` |
| `ul`, `ol` | `flex flex-col` |
| `li` | `flex items-center` |
| `p` | `text-base` |
| `label` | `text-sm` |
| `form` | `flex flex-col gap-4` |

用户属性会在 `styled` 之后应用，因此后续值可以覆盖默认值：

```rust
rsx! {
    <h1 styled class="text-xl">{title.as_str()}</h1>
}
```
