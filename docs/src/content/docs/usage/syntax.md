---
title: Syntax Reference
description: Elements, attributes, children, fragments, conditionals, and special GPUI tags.
---

Lowercase tags such as `div` build GPUI elements. Use the [syntax gallery](/gpui-rsx/examples/demos/) to try the examples in a native window.

## Elements

RSX elements use an HTML-like shape:

```rust
rsx! {
    <tag attr value={expr}>
        {child_expr}
    </tag>
}
```

Common HTML-like tags map to `div()` because GPUI does not expose browser DOM nodes:

| Group | Tags |
| --- | --- |
| Structure | `div`, `span`, `section`, `article`, `header`, `footer`, `main`, `nav`, `aside` |
| Text | `h1`, `h2`, `h3`, `h4`, `h5`, `h6`, `p`, `label`, `a` |
| Forms | `button`, `input`, `textarea`, `select`, `form` |
| Lists | `ul`, `ol`, `li` |

These names do not supply HTML semantics: `<input />` is not an editable input,
`<button />` does not add a component library's keyboard or focus behavior, and
`<form>` does not submit data. `styled` adds style defaults only. Use explicit
component constructors for controls, as shown under [Components](/gpui-rsx/usage/components/).

Self-closing and paired tags are equivalent when there are no children:

```rust
rsx! { <div flex /> }
rsx! { <div flex></div> }
```

## Special Tags

Some tags use GPUI constructors directly:

| RSX | Generated constructor |
| --- | --- |
| `<svg src={path} />` | `svg().path(path)` |
| `<svg src={path} timedTransformation={(anim, transform)} />` | `svg().path(path).with_timed_transformation(anim, transform)` |
| `<img src={source} />` | `img(source)` |
| `<img source={source} />` | `img(source)` |
| `<canvas prepaint={prepaint} paint={paint} />` | `canvas(prepaint, paint)` |
| `<uniform_list count={n} render={render} />` | `uniform_list(auto_id, n, render)` |
| `<uniform_list id="rows" count={n} render={render} />` | `uniform_list("rows", n, render)` |

`img` requires `src` or `source`. `canvas` requires both `prepaint` and `paint`. `uniform_list` requires `count` (`itemCount` / `item_count`) and `render`; inside `{for ...}` it requires `id` or `key`.

## More syntax

- **Build a view**: [Attributes and aliases](/gpui-rsx/usage/attributes/), [Children and fragments](/gpui-rsx/usage/children/), [Loops and conditions](/gpui-rsx/usage/control-flow/)
- **Handle interactions**: [Events and state](/gpui-rsx/usage/events/), [IDs and keys](/gpui-rsx/usage/ids/)
- **Reuse UI**: [Component constructors](/gpui-rsx/usage/components/), [Defining components](/gpui-rsx/usage/define-components/), [Slots and styles](/gpui-rsx/usage/slots/), [Callbacks and generics](/gpui-rsx/usage/props/)
- **Style elements**: [Classes](/gpui-rsx/usage/class/), [Theme tokens](/gpui-rsx/guides/theming/)
