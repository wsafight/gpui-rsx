---
title: Rust types and ownership
description: Resolve `IntoElement` bounds, moves out of `self` and incompatible fragment types.
---

Resolve `IntoElement` bounds, moves out of `self` and incompatible fragment types.

## `IntoElement` Is Not Implemented

Children must be valid GPUI child values. Handle `Option` values explicitly:

```rust
rsx! {
    <div>{self.optional_text.as_deref().unwrap_or("")}</div>
}
```

Or render conditionally:

```rust
rsx! {
    <div>
        {if let Some(text) = &self.optional_text {
            rsx! { <span>{text.as_str()}</span> }
        } else {
            rsx! { <span /> }
        }}
    </div>
}
```

## Cannot Move Out of `self`

Iterate by reference:

```rust
rsx! {
    <ul>
        {for item in &self.items {
            <li>{item.name.as_str()}</li>
        }}
    </ul>
}
```

## Mixed Fragment Root Types

Fragments expand to `vec![...]`. If root element concrete types differ, wrap them or erase the type:

```rust
rsx! {
    <div>
        {self.render_header()}
        {self.render_custom_button()}
    </div>
}
```
