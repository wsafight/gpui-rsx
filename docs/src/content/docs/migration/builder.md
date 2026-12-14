---
title: Rewriting GPUI builders
description: Compare GPUI calls with their RSX equivalents for elements, children, events, lists and conditional views.
---

Compare GPUI calls with their RSX equivalents for elements, children, events, lists and conditional views.

GPUI-RSX can be adopted incrementally. Manual GPUI builders and RSX output are both normal GPUI elements, so they can live side by side.

## Elements and Attributes

Before:

```rust
div()
    .flex()
    .flex_col()
    .gap(px(16.0))
    .bg(rgb(0x3b82f6))
```

After:

```rust
rsx! {
    <div class="flex flex-col gap-[16px] bg-blue-500" />
}
```

Use direct attributes when the source code already has a typed Rust value:

```rust
rsx! {
    <div w={px(width)} bg={self.background_color()} />
}
```

## Children

Before:

```rust
div()
    .child("Hello")
    .child(div().child("World"))
    .child(button().child("Click"))
```

After:

```rust
rsx! {
    <div>
        "Hello"
        <span>{"World"}</span>
        <button>{"Click"}</button>
    </div>
}
```

## Events

Before:

```rust
button()
    .on_click(cx.listener(|view, _event, _window, cx| {
        view.count += 1;
        cx.notify();
    }))
    .child("Click")
```

After:

```rust
rsx! {
    <button onClick={cx.listener(|view, _event, _window, cx| {
        view.count += 1;
        cx.notify();
    })}>
        {"Click"}
    </button>
}
```

## Lists

Before:

```rust
let mut list = div().flex().flex_col();

for item in &self.items {
    list = list.child(div().child(item.name.clone()));
}

list
```

After:

```rust
rsx! {
    <div class="flex flex-col">
        {for item in &self.items {
            <div>{item.name.as_str()}</div>
        }}
    </div>
}
```

If rows are stateful, add `key={...}`:

```rust
rsx! {
    <div class="flex flex-col">
        {for item in &self.items {
            <button key={item.id} onClick={handler}>
                {item.name.as_str()}
            </button>
        }}
    </div>
}
```

## Conditional Rendering

Use Rust conditionals for different children:

```rust
rsx! {
    <div>
        {if show_message {
            rsx! { <span>{"Message visible"}</span> }
        } else {
            rsx! { <span>{"Message hidden"}</span> }
        }}
    </div>
}
```

Use `when` when the same element receives optional builder calls:

```rust
rsx! {
    <div when={(show_message, |el| el.child("Message visible"))} />
}
```
