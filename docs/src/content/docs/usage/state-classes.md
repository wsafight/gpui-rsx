---
title: Hover, focus and active styles
description: Attach interaction styles to the element with a prefix or a dedicated class attribute.
---

Attach interaction styles to the element with a prefix or a dedicated class attribute.

## State Variants & State Class Attributes

Static literals support inline state prefixes: `hover:`, `focus:`, `focus-visible:`, `active:`, `group-hover:`, and `group-active:` (including named groups like `group-hover/menu:`).

You can also group state styles into dedicated attributes:

```rust
rsx! {
    <button
        class="px-4 py-2 rounded-md bg-blue-500 text-white"
        hoverClass="bg-blue-600"
        focusClass="border-blue-500"
        activeClass="opacity-75"
    />
}
```

- `hoverClass`, `focusClass`, and `activeClass` accept string literals only and reject element-level stateful classes such as `overflow-scroll` or `debug-outline`.
- `active:` and `activeClass` automatically inject a GPUI ID because GPUI's `active` hook is stateful; `hoverClass` and `focusClass` do not.

## When styles do not apply

Keep state variants in static strings. If a state class is rejected, compare it with the examples in [Class errors](/gpui-rsx/troubleshooting/classes/).
