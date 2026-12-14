---
title: Counter walkthrough
description: See how tags, attributes and event handlers in a counter translate into GPUI calls.
---

See how tags, attributes and event handlers in a counter translate into GPUI calls.

## Core mental model

- **Controls:** Lowercase `button`, `input` and `form` are GPUI containers, not browser controls. Use [components](/gpui-rsx/usage/components/) such as `<Button("save") label="Save" primary />` for native behavior.
- **Spacing:** `gap-4` means `4px` by default. Use `rsx_tw!` or configure [`rsx.toml`](/gpui-rsx/guides/theming/) for a 4px scale (`gap-4` becomes `16px`).

## Elements & text children

Every element expands into a GPUI builder chain. Mix string literals and Rust expressions freely inside tags:

```rust
rsx! {
    <div>
        "Count: "
        {self.count.to_string()}
    </div>
}
// Expands to:
// div().child("Count: ").child(self.count.to_string())
```

## Flags, value attributes & aliases

| RSX syntax | Expands to | When to use |
| --- | --- | --- |
| `<div flex flex_col rounded_md />` | `.flex().flex_col().rounded_md()` | Zero-argument builder flags |
| `<div gap={px(16.0)} bg={rgb(0x3b82f6)} />` | `.gap(px(16.0)).bg(rgb(0x3b82f6))` | Typed Rust values & theme colors |
| `<button onClick={handler} textColor={rgb(0xffffff)} />` | `.on_click(handler).text_color(...)` | CamelCase aliases for GPUI snake_case methods |

## Static & conditional `class`

The macro parses literal classes in both branches at compile time. The view still evaluates `selected` and `disabled` at runtime:

```rust
rsx! {
    <div
        class={[
            "flex items-center p-8 rounded-md",
            if selected { "bg-blue-500 text-white" } else { "bg-gray-100" },
            disabled && "opacity-50",
        ]}
        w={px(self.sidebar_width)}
        bg={cx.theme().background}
    >
        {label.as_str()}
    </div>
}
```

If a class string is assembled at runtime (`class={row_class}`), GPUI-RSX generates a compact `StyleRefinement` matcher. Dynamic strings do not support state variants (`hover:`, `active:`) or stateful scroll classes—see [Class Handling](/gpui-rsx/usage/class/) for the full matrix.

## Interactive controls & keyed lists

- **Components:** Pass constructor arguments in parentheses (`<Button("save") ... />` → `Button::new("save")`).
- **Events:** Wrap updates in `rsx_listener!(cx, notify, |view, _, _, _| { ... })` to mutate state and trigger a redraw automatically, or pass `cx.listener(...)` directly.
- **Lists:** Add `key={...}` to interactive elements inside `{for ...}` so GPUI preserves element identity across updates. For uniform-height lists with hundreds or thousands of rows, switch to `<uniform_list>`.

```rust
rsx! {
    <ul>
        {for task in &self.tasks {
            <li key={task.id} onClick={handler}>
                {task.title.as_str()}
            </li>
        }}
    </ul>
}
```

Run the complete example in [Getting started](/gpui-rsx/getting-started/).
