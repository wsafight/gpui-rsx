---
title: Events and state
description: Choose where to call `cx.notify()` when an event changes your view. Avoid notifying twice for one update.
---

Choose where to call `cx.notify()` when an event changes your view. Avoid notifying twice for one update.

## Event listeners

`InteractiveText` also accepts two arguments through `onClick` or `on_click`:

```rust
rsx! {
    <div base={InteractiveText::new("text", StyledText::new("reserve"))}
        onClick={(vec![0..7], |_, _, _| {})} />
}
```

This expands to `.on_click(ranges, listener)`. Ordinary `Div` listeners keep
the single-argument form `onClick={listener}`.

For view callbacks, the optional `rsx_listener!` macro keeps GPUI's four-argument
`(view, event, window, cx)` handler signature:

```rust
use gpui_rsx::rsx_listener;

rsx! {
    <button onClick={rsx_listener!(cx, notify, |view, _, _, _| {
        view.count += 1;
    })}>{"Increment"}</button>
}
```

`rsx_listener!(cx, handler)` delegates to `cx.listener(handler)` and leaves notification
to the handler. The explicit `notify` form calls `cx.notify()` after normal return,
including early return with no state change; avoid another unconditional notification
inside that handler. Context and handler expressions each evaluate once. `move` closures
and function expressions work; callbacks remain synchronous `Fn`, with no panic or async
notification guarantee. For event field access, generic inference may need a type such
as `event: &MouseDownEvent`. Mouse button tuples keep their ordinary syntax:
`onMouseDown={(MouseButton::Right, rsx_listener!(cx, notify, handler))}`.

## Explicit state updates

`rsx_update!(view, cx, update)` runs a synchronous `FnOnce` with the mutable view and
its matching `Context<View>`, calls `cx.notify()` after normal return and returns the
updater's result. Several field changes can share one notification:

```rust
use gpui_rsx::{rsx_listener, rsx_update};

rsx! {
    <div onClick={rsx_listener!(cx, |view, _, _, cx| {
        rsx_update!(view, cx, |view, _| {
            view.count += 1;
            view.label = String::from("updated");
        });
    })}>{"Update"}</div>
}
```

View, context and updater expressions each evaluate once. Moved values and borrowed
captures are supported; the updater does not need to be `'static`. Early return and
unchanged fields still notify. Use the plain listener form above, since `rsx_update!`
owns notification. The macro does not intercept other assignments, roll back on panic
or notify on asynchronous completion. Use another entity update when an async result
is ready. The entity and its lifecycle remain managed by GPUI.

Each invocation calls `cx.notify()` independently; the macro does not batch separate
calls or suppress notifications made inside the update closure.
