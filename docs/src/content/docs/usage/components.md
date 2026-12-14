---
title: Component constructors
description: Use constructors, module paths and existing GPUI builders in RSX tags.
---

Choose a constructor based on the builder you have: a function, a type with `new`, or an existing value.

## Functions and paths

Unknown single-segment tags are treated as constructor functions:

```rust
rsx! {
    <MyComponent title={"Inbox"} />
}
```

Path-qualified tags call the path:

```rust
rsx! {
    <ui::TaskCard title={task.title.clone()} />
}
```

## Constructor arguments and `base`

Pass constructor arguments in parentheses for types constructed with `Type::new(...)` (or lowercase factory functions), or use `base={expr}` when passing a preconfigured builder:

```rust
use gpui::component::button::Button;
use gpui::component::Sizable as _;

rsx! {
    <Button("save")
        label={"Save"}
        small
    />
}
```

`base` is consumed by the macro. It does not generate a `.base(...)` method call, and cannot be combined with `<Tag(...)>` on the same element.

| Construction need | Recommended form |
| --- | --- |
| Builder with a zero-argument constructor (`#[component]`) | `<Card title="Inbox" />` or `<ui::Card ... />` |
| `Type::new(...)` or factory function arguments | `<Button("save") ... />`, `<Tab() ... />`, or `<widget("a") ... />` |
| Preconfigured builder expression | `<Button base={Button::new("save")} ... />` |
| Optional props | Declare `#[prop(default)]` or `#[prop(default = expr)]`; omit the prop to use its default |
| Named slots and style forwarding | Declare `#[slot]` (`<div slot="header">`) and `#[style] style: StyleRefinement` |
| Heterogeneous roots or stored child collections | Use [`rsx_fragment!`](/gpui-rsx/usage/children/#fragments), then `{...parts}` |
| Several roots that need concrete builder methods | Keep an ordinary `rsx!` fragment with compatible root types |

`base` evaluates once and keeps the builder's own setters. Pass event callbacks
according to that builder's API; an `onClick` prop on a component is not automatically
a view listener. Prefer camelCase for GPUI event attributes and snake_case for direct
native methods; both supported spellings generate the same calls.

To create your own component, see [Defining components](/gpui-rsx/usage/define-components/).
