---
title: Events and rendering
description: Check redraw notifications, event callbacks and the order of style overrides.
---

Check redraw notifications, event callbacks and the order of style overrides.

## UI Does Not Update

After mutating view state, call `cx.notify()` once:

```rust
onClick={cx.listener(|view, _, _window, cx| {
    view.count += 1;
    cx.notify();
})}
```

Also check that the `rsx!` expression is returned from `render` without a trailing semicolon:

```rust
fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
    rsx! { <div>{"Content"}</div> }
}
```

## Events Do Not Fire

Check the handler signature expected by the GPUI method you are calling. For repeated stateful event targets, ensure the element has a `key` or explicit `id`.

## `groupDragOver` Is Rejected

`groupDragOver` is not exposed as an RSX attribute because GPUI needs the drag data type at the
call site:

```rust
// Wrong
rsx! {
    <div groupDragOver={("items", |style| style.opacity(0.75))} />
}
```

Call GPUI directly through `when` or `base` so the type parameter is explicit:

```rust
rsx! {
    <div
        when={(drag_enabled, |el| {
            el.group_drag_over::<MyDragData>("items", |style| style.opacity(0.75))
        })}
    />
}
```

## Styling Does Not Apply

Use `rsx_expand!` to inspect generated methods:

```rust
let preview = gpui_rsx::rsx_expand! {
    <div class="flex gap-4 bg-blue-500" />
};
```

Remember that GPUI-RSX is not Tailwind CSS. State variants such as `hover:bg-blue-500` map to GPUI's `.hover(...)`, but responsive and media variants such as `md:` and `dark:` have no GPUI equivalent; compute the condition and use `when` instead.
