---
title: Loops and conditions
description: Repeat elements with `for`. Use Rust branches to change the subtree or `when` to change one builder call.
---

Repeat elements with `for`. Use Rust branches to change the subtree or `when` to change one builder call.

## For Loops

Use `{for pattern in iter { ... }}` to render an iterator as children:

```rust
rsx! {
    <ul>
        {for (index, item) in items.iter().enumerate() {
            <li>{format!("{}: {}", index, item.name)}</li>
        }}
    </ul>
}
```

If a loop body contains stateful elements, add `key={...}` or `id={...}`. See [IDs and Keys](/gpui-rsx/usage/ids/).

## Conditional Rendering

Rust expressions work inside children:

```rust
rsx! {
    <div>
        {if let Some(user) = &self.user {
            rsx! { <span>{user.name.as_str()}</span> }
        } else {
            rsx! { <span>{"Guest"}</span> }
        }}
    </div>
}
```

Use `when` to conditionally transform the element being built:

```rust
rsx! {
    <div
        class="px-4 py-2"
        when={(active, |el| el.bg(rgb(0x3b82f6)).text_color(rgb(0xffffff)))}
    >
        {"Status"}
    </div>
}
```

Use `whenSome` when the conditional value is an `Option`:

```rust
rsx! {
    <div whenSome={(custom_width, |el, width| el.w(px(width)))} />
}
```

Use `whenClass` for conditional static class strings:

```rust
rsx! {
    <div
        class="px-2"
        whenClass={(active, "bg-neutral-900 text-white")}
        whenClass={(!active, "text-neutral-600")}
    />
}
```

`whenClass` requires a string literal and rejects stateful classes such as `overflow-scroll`. Use `when` for ID-sensitive methods.

For interactive rows, see [IDs and keys](/gpui-rsx/usage/ids/).
