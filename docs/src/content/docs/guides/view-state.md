---
title: Event handlers and conditional styles
description: Move business logic into a method and let the view choose styles or child elements based on state.
---

Move business logic into a method and let the view choose styles or child elements based on state.

## Keep Event Logic Out of Markup

Small listeners are fine inline. Move real behavior into named methods:

```rust
impl MyView {
    fn handle_submit(&mut self, _event: &ClickEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if self.validate() {
            self.submit(cx);
            cx.notify();
        }
    }
}

rsx! {
    <button onClick={cx.listener(Self::handle_submit)}>
        {"Submit"}
    </button>
}
```

Batch related state changes before a single `cx.notify()`:

```rust
onClick={cx.listener(|view, _, _window, cx| {
    view.count += 1;
    view.last_update = Instant::now();
    view.recompute_summary();
    cx.notify();
})}
```

## Use Conditional Forms Deliberately

Use Rust `if` or `match` when children differ:

```rust
rsx! {
    <div>
        {if self.items.is_empty() {
            rsx! { <p class="text-gray-500">{"No items"}</p> }
        } else {
            self.render_items()
        }}
    </div>
}
```

Use `when` when the same element gets optional builder calls:

```rust
rsx! {
    <div
        class="px-4 py-2"
        when={(self.has_error, |el| el.bg(rgb(0xfef2f2)).text_color(rgb(0xb91c1c)))}
    >
        {message.as_str()}
    </div>
}
```

Use `whenSome` for optional values:

```rust
rsx! {
    <div whenSome={(self.max_width, |el, width| el.max_w(px(width)))} />
}
```

## Style by Stability

Pick the simplest compile-time styling form that matches how dynamic a value is:

| Situation | Recommended form | Cost |
| --- | --- | --- |
| Fixed layout and colors | `class="flex flex-col gap-4 p-4"` | Compile-time |
| Toggling known utility groups | `class={["flex p-8", selected && "bg-blue-500 text-white"]}` or `whenClass` | Compile-time |
| Computed Rust number or color | `w={px(self.sidebar_width)}` or `bg={cx.theme().background}` | Compile-time |
| Arbitrary conditional GPUI builder calls | `when={(cond, \|el\| ...)}` / `whenSome` | Compile-time |
| Externally assembled class strings | `class={runtime_string}` | Runtime `StyleRefinement` matcher |

Use literal classes for stable structure:

```rust
rsx! {
    <div class="flex flex-col gap-4 p-4 bg-white border border-gray-200 rounded-md" />
}
```

Use composable class arrays or `whenClass` for small static variants:

```rust
rsx! {
    <button
        class={[
            "px-8 py-4 rounded-md",
            if selected { "bg-blue-500 text-white" } else { "bg-gray-100 text-gray-900" },
            disabled && "opacity-50",
        ]}
    >
        {label.as_str()}
    </button>
}
```

Use direct attributes when a value is already a Rust expression:

```rust
rsx! {
    <aside class="min-w-0 border-r border-gray-200" w={px(self.sidebar_width)} />
}
```

Reserve dynamic `class={expr}` for strings genuinely assembled at runtime, and keep them short and predictable.
