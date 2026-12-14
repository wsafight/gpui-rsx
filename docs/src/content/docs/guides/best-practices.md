---
title: Best Practices
description: Organize views, keep state updates explicit, and choose IDs and classes that survive refactoring.
---

Use these patterns when a view grows beyond a short render method. The [Incident Console](/gpui-rsx/examples/incident-console/) shows how the pieces fit together in a runnable application.

## Structure Views by Workflow

Extract reusable UI into methods or small builders once a render block stops being easy to scan:

```rust
impl MyView {
    fn render_header(&self) -> impl IntoElement {
        rsx! {
            <header class="flex items-center justify-between p-4 border-b border-gray-200">
                <h1 styled>{self.title.as_str()}</h1>
                {self.render_actions()}
            </header>
        }
    }

    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        rsx! {
            <div class="flex flex-col h-full">
                {self.render_header()}
                <main class="flex-1 min-h-0">{self.render_content()}</main>
            </div>
        }
    }
}
```

Prefer extraction around real concepts such as header, sidebar, row, editor, and status panel. Avoid splitting every small element into a separate method.

## Keep Types Predictable

GPUI-RSX generates normal Rust expressions, so Rust type rules still apply. Return `impl IntoElement` from render helpers:

```rust
fn render_item(&self, item: &Item) -> impl IntoElement {
    rsx! {
        <li class="flex items-center gap-2">
            {item.name.as_str()}
        </li>
    }
}
```

When branch types become awkward, wrap the branch output in a common parent:

```rust
fn render_body(&self) -> impl IntoElement {
    rsx! {
        <div>
            {match &self.state {
                State::Loading => rsx! { <span>{"Loading"}</span> },
                State::Ready(data) => rsx! { <section>{data.title.as_str()}</section> },
                State::Error(error) => rsx! { <p class="text-red-600">{error.as_str()}</p> },
            }}
        </div>
    }
}
```

## Common patterns

- [Borrow data and virtualize long lists](/gpui-rsx/guides/lists/)
- [Separate event handlers from conditional styles](/gpui-rsx/guides/view-state/)

## Debug Macro Output

Use `rsx_expand!` for a local preview:

```rust
let preview = gpui_rsx::rsx_expand! {
    <div class="flex gap-4 bg-blue-500" />
};
```

For full type checking and compiler diagnostics, still rely on `cargo check` or the repository's demo check:

```bash
cargo check --manifest-path demo/Cargo.toml --bins --locked
```

## Avoid These Patterns

Avoid a single huge RSX block. Split by UI concepts once scanning becomes hard.

Avoid cloning values only to satisfy children. Prefer `as_str()`, references, or small render helper methods.

Avoid using `key` as a general list marker. It only affects elements that need a generated stateful ID.

Avoid depending on Tailwind variants GPUI cannot express, such as `md:` breakpoints or `dark:`. State variants (`hover:`, `active:`, `focus:`, group variants) are supported; for everything else use GPUI methods, `when`, or explicit state.
