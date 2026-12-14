---
title: Callbacks and generics
description: Pass closures to callback props, supply optional values, and specify generic arguments when inference fails.
---

Pass closures to callback props, supply optional values, and specify generic arguments when inference fails.

## Callbacks and default values

`Box<dyn Fn...>` and `Rc<dyn Fn...>` setters take `impl Fn... + 'static` like GPUI's own
event setters, so closure arguments are inferred (`on_press={|_, _, _| ...}`) and declared
`Send`, `Sync` and lifetime bounds are kept. To pass an existing shared callback, forward it:
`on_run={{ let run = run.clone(); move || run() }}`.

Callback defaults can construct their container directly, for example
`#[prop(default = Box::new(|_, _, _| {}))]` on a boxed GPUI handler. The default is
coerced to the declared callback type, so closure arguments infer as they do in setters.

The macro recognizes callbacks by their written type, so a `type OnPress = Rc<dyn Fn(...)>`
alias is treated as an ordinary value prop. To name a long handler signature, declare a
trait alias and mark the prop with `#[prop(callback)]` (combinable with `default`); closures
still infer their arguments through the supertrait:

```rust
trait OnPress: Fn(&ClickEvent, &mut Window, &mut App) {}
impl<F: Fn(&ClickEvent, &mut Window, &mut App)> OnPress for F {}

#[component]
fn Pressable(#[prop(callback)] on_press: Rc<dyn OnPress>) -> impl IntoElement {
    div().id("pressable").on_click(move |e, w, cx| on_press(e, w, cx))
}
let pressable = rsx! { <Pressable on_press={|_, window, _| window.refresh()} /> };
```

`#[prop(callback)]` on a `type` alias is a compile error that points to this pattern.

## Optional props

`Option<T>` setters accept `T`, `Some(T)` or `None`; the inner value must already have type
`T` (for `Option<SharedString>`, convert a string to `SharedString` first).

```rust
#[component]
fn Action<T: Into<gpui::SharedString>>(
    label: T,
    on_run: std::rc::Rc<dyn Fn()>,
    #[prop(default)] hint: Option<gpui::SharedString>,
) -> impl gpui::IntoElement {
    let _ = (on_run, hint);
    div().child(label.into())
}
let action = rsx! {
    <Action label={String::from("Run")} on_run={|| println!("run")}
        hint={gpui::SharedString::from("Ready")} />
};
```

## Generic arguments

Type and const generics, defaults and `where` clauses are preserved. Function components
add `'static` bounds required by GPUI. Types can infer from a prop typed directly as `T`;
use explicit constructor arguments when inference is insufficient, for example
`<ArrayCard base={ArrayCard::<3>()} values={[1, 2, 3]} />`. Tags use module paths rather
than turbofish syntax. Generic struct components must satisfy their own GPUI trait bounds.
