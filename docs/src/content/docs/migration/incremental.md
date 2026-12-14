---
title: Adopting RSX incrementally
description: Keep existing views working while moving one subtree at a time into `rsx!`.
---

Keep existing views working while moving one subtree at a time into `rsx!`.

## Incremental Migration Plan

1. Add `gpui_rsx::rsx` imports in one view module.
2. Convert a small static subtree first.
3. Convert child lists and repeated rows after the static structure compiles.
4. Add `key={...}` only to repeated elements that need stateful IDs.
5. Run `cargo check` after each meaningful step.

Hybrid code is fine:

```rust
rsx! {
    <div>
        {self.legacy_gpui_builder()}
        <section class="flex flex-col gap-4">
            {self.render_new_rsx_panel()}
        </section>
    </div>
}
```

## Common Migration Patterns

| Manual GPUI | GPUI-RSX |
| --- | --- |
| `div().child("Hello")` | `rsx! { <div>{"Hello"}</div> }` |
| `div().child(format!("Count: {count}"))` | `rsx! { <div>{format!("Count: {count}")}</div> }` |
| `.w(px(200.0)).h(px(100.0))` | `<div w={px(200.0)} h={px(100.0)} />` |
| `.flex().gap(px(4.0))` | `<div class="flex gap-4" />` |
| builder constructor with arguments | `<Button base={Button::new("id")} />` |

[See before and after examples](/gpui-rsx/migration/builder/)
