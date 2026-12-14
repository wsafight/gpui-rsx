---
title: Tag and parser errors
description: Check closing tags, child expressions and braces around loop bodies.
---

Check closing tags, child expressions and braces around loop bodies.

## Closing Tag Mismatch

Example error:

```text
Closing tag `</span>` does not match opening tag `<div>`.
```

Fix the nesting:

```rust
// Wrong
rsx! {
    <div>
        <span>{"Text"}</div>
    </span>
}

// Correct
rsx! {
    <div>
        <span>{"Text"}</span>
    </div>
}
```

## Unclosed Tag or Fragment

Add the missing closing tag:

```rust
// Wrong
rsx! {
    <div>{"Content"}
}

// Correct
rsx! {
    <div>{"Content"}</div>
}
```

## Unexpected Child Token

Bare identifiers are not children. Wrap expressions in braces:

```rust
// Wrong
rsx! { <div>count</div> }

// Correct
rsx! { <div>{count}</div> }
```

String literals can be written directly:

```rust
rsx! { <div>"Count"</div> }
```

## For Loop Body Missing Braces

The loop body must be a braced RSX body:

```rust
// Wrong
rsx! {
    <ul>
        {for item in items
            <li>{item}</li>
        }
    </ul>
}

// Correct
rsx! {
    <ul>
        {for item in items {
            <li>{item}</li>
        }}
    </ul>
}
```
