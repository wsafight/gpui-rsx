---
title: Attributes and aliases
description: Use flags for methods without arguments, braces for Rust values, and tuples for multiple arguments.
---

Use flags for methods without arguments, braces for Rust values, and tuples for multiple arguments.

## Attributes

Flag attributes become zero-argument methods:

```rust
rsx! { <div flex flex_col items_center /> }
```

Value attributes become one-argument methods:

```rust
rsx! {
    <div gap={px(16.0)} bg={rgb(0x3b82f6)} />
}
```

Multi-argument GPUI methods use tuple syntax:

```rust
rsx! {
    <div onMouseDown={(MouseButton::Left, handler)} />
}
```

## Attribute aliases

CamelCase aliases map to GPUI snake_case methods where needed:

| RSX attribute | GPUI method |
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

`externalDragPayload` must follow `onDrag` on the same element and use the same dragged value type,
matching GPUI's method contract. The macro preserves attribute order; it does not reorder these calls.

`whiteSpace` is intentionally rejected. Use GPUI's supported whitespace helpers through class utilities such as `whitespace-nowrap`, or direct GPUI methods when available.

## Special Attributes

`visible={bool}` maps to `.visible()` or `.invisible()` while evaluating the expression once:

```rust
rsx! {
    <div visible={self.show_sidebar} />
}
```

`grayscale` maps to `.grayscale(true)`:

```rust
rsx! {
    <img src={source} grayscale />
}
```

`styled` injects default classes for semantic tags before user attributes:

| Tag | Default classes |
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

User attributes are applied after `styled`, so later values can override defaults:

```rust
rsx! {
    <h1 styled class="text-xl">{title.as_str()}</h1>
}
```
