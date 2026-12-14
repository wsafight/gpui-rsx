---
title: Children and fragments
description: Use a child expression for a single value, a spread for a collection, and a fragment for adjacent elements.
---

Use a child expression for a single value, a spread for a collection, and a fragment for adjacent elements.

## Children

String literals are valid children:

```rust
rsx! { <div>"Hello"</div> }
```

Rust expressions are wrapped in braces:

```rust
rsx! {
    <div>
        {format!("Count: {}", self.count)}
        {self.render_footer()}
    </div>
}
```

Nested elements become `.child(...)` calls:

```rust
rsx! {
    <section>
        <h1 styled>{"Title"}</h1>
        <p>{"Body"}</p>
    </section>
}
```

Use spread children for existing iterables:

```rust
rsx! {
    <div>
        {...rows}
    </div>
}
```

## Fragments

Fragments return multiple root elements:

```rust
rsx! {
    <>
        <div>{"First"}</div>
        <div>{"Second"}</div>
    </>
}
```

A fragment expands to `vec![...]`. Mixed concrete root types may need `into_any_element()` or a common wrapper element. A root fragment that contains a `for` loop or a `{...spread}` expands to a `Vec<AnyElement>` instead, so every element keeps its order.

Use `rsx_fragment!` to always return `Vec<gpui::AnyElement>`, including mixed root types:

```rust
let parts = gpui_rsx::rsx_fragment! {
    <>
        <div />
        <div id="stateful" />
    </>
};
rsx! { <div>{...parts}</div> }
```

It follows the same spacing scale and project configuration as `rsx!`. A single root
returns a one-element vector, and an empty fragment returns an empty vector. Ordinary
`rsx!` fragments keep their existing concrete element types.

Fragments can also be nested:

```rust
rsx! {
    <div>
        <><span>{"First"}</span><span>{"Second"}</span></>
        {for item in items {
            <><span>{item.name.clone()}</span><span>{"Details"}</span></>
        }}
    </div>
}
```

A nested group adds its children directly, preserving order without a wrapper or an extra
runtime vector. Empty groups are allowed. Inside loops, stateful descendants still need
`key` or `id`. Formatting, diagnostics and preview retain or traverse the group as appropriate.
