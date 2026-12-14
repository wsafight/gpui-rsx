---
title: 回调、可选属性与泛型
description: 给回调属性传闭包，为可选属性赋值，并在类型推导失败时显式指定泛型参数。
---

给回调属性传闭包，为可选属性赋值，并在类型推导失败时显式指定泛型参数。

## 回调与默认值

`Box<dyn Fn...>` / `Rc<dyn Fn...>` 的 setter 与 GPUI 自带的事件 setter 一样接收
`impl Fn... + 'static`，闭包参数可自动推导（`on_press={|_, _, _| ...}`），并保留声明的
`Send`、`Sync` 和生命周期约束。传入已有的共享回调时需转发：
`on_run={{ let run = run.clone(); move || run() }}`。

回调默认值可直接构造容器，例如在 Box GPUI 处理函数上写
`#[prop(default = Box::new(|_, _, _| {}))]`。默认值会转换为声明的回调类型，闭包参数与 setter
一样可自动推导。

宏按书写出的类型识别回调，因此 `type OnPress = Rc<dyn Fn(...)>` 这样的类型别名会被当作普通值属性。
需要给较长的处理函数签名起名时，请声明 trait 别名并给属性加上 `#[prop(callback)]`（可与 `default`
组合）；闭包仍可通过 supertrait 推导参数：

```rust
trait OnPress: Fn(&ClickEvent, &mut Window, &mut App) {}
impl<F: Fn(&ClickEvent, &mut Window, &mut App)> OnPress for F {}

#[component]
fn Pressable(#[prop(callback)] on_press: Rc<dyn OnPress>) -> impl IntoElement {
    div().id("pressable").on_click(move |e, w, cx| on_press(e, w, cx))
}
let pressable = rsx! { <Pressable on_press={|_, window, _| window.refresh()} /> };
```

对 `type` 别名使用 `#[prop(callback)]` 会产生编译错误，并提示改用上述写法。

## 可选属性

`Option<T>` 可接收 `T`、`Some(T)` 或 `None`；内部值必须已经是 `T` 类型，
例如 `Option<SharedString>` 需先将字符串转为 `SharedString`。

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

## 泛型参数

类型泛型、const 泛型、默认类型和 `where` 条件都会保留。函数组件自动添加 GPUI 所需的
`'static` 约束。类型为 `T` 的 prop 可帮助推导泛型；无法推导时，在构造函数上显式指定：
`<ArrayCard base={ArrayCard::<3>()} values={[1, 2, 3]} />`。
标签支持模块路径，不支持 turbofish 写法。泛型结构体需满足自身的 GPUI trait 约束。
