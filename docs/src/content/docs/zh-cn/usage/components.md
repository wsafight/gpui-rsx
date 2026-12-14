---
title: 组件构造与复用
description: 根据手头的构造器选择写法：调用函数、给 `new` 传参，或复用已有的 builder。
---

根据手头的构造器选择写法：调用函数、给 `new` 传参，或复用已有的 builder。

## 函数与模块路径

未知的单段标签会被视为构造函数：

```rust
rsx! {
    <MyComponent title={"Inbox"} />
}
```

路径标签会调用对应路径：

```rust
rsx! {
    <ui::TaskCard title={task.title.clone()} />
}
```

## 构造参数与 `base`

通过 `Type::new(...)` 构造的类型（或小写工厂函数）可以直接在标签名后使用括号传参；复用预先配置的 builder 时则使用 `base={expr}`：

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

`base` 会被宏消费，不会生成 `.base(...)` 方法调用，也不能与 `<Tag(...)>` 同时出现在同一元素上。

| 构造需求 | 推荐写法 |
| --- | --- |
| 有无参构造函数的 builder（`#[component]`） | `<Card title="Inbox" />` 或 `<ui::Card ... />` |
| `Type::new(...)` 或工厂函数参数 | `<Button("save") ... />`、`<Tab() ... />` 或 `<widget("a") ... />` |
| 复用已配置的 builder 表达式 | `<Button base={Button::new("save")} ... />` |
| 可省略的属性 | 声明 `#[prop(default)]` 或 `#[prop(default = expr)]`；省略属性时使用默认值 |
| 具名插槽与样式透传 | 声明 `#[slot]`（配合 `<div slot="header">`）与 `#[style] style: StyleRefinement` |
| 不同类型的根节点，或需要保存的子节点集合 | 使用 [`rsx_fragment!`](/gpui-rsx/zh-cn/usage/children/#fragment)，再用 `{...parts}` 展开 |
| 多个根节点还需调用具体 builder 方法 | 保留普通 `rsx!` Fragment，并使用兼容的根节点类型 |

`base` 只求值一次，并保留 builder 自身的 setter。事件回调遵循该 builder 的 API；
组件上的 `onClick` prop 不会自动变成视图 listener。建议 GPUI 事件属性使用 camelCase，
直接调用原生方法时使用 snake_case；两种已支持的拼写会生成相同调用。

要编写自己的组件，请看[定义函数和结构体组件](/gpui-rsx/zh-cn/usage/define-components/)。
