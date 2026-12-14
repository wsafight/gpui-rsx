---
title: 定义函数和结构体组件
description: 把 `#[component]` 标在同步函数或具名字段结构体上，生成带类型检查的属性 builder。
---

把 `#[component]` 标在同步函数或具名字段结构体上，生成带类型检查的属性 builder。

## 函数式组件

在同步函数上使用 `#[component]`，即可生成与结构体组件相同的属性 builder。
函数体在 GPUI 渲染该元素时执行：

```rust
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::{component, rsx};

#[component]
fn Badge(
    label: SharedString,
    #[prop(default)] highlighted: bool,
    #[prop(default = 2)] depth: u8,
    #[children] children: Vec<AnyElement>,
    #[context] cx: &mut App,
) -> impl IntoElement {
    let _ = (cx, depth);
    rsx! {
        <div class="flex gap-2" whenClass={(highlighted, "bg-blue-500")}>
            {label}{...children}
        </div>
    }
}

let badge = rsx! {
    <Badge label="Inbox" highlighted>
        <><span>{"3 unread"}</span><span>{"!"}</span></>
    </Badge>
};
```

| 注解 | 作用 | 支持的类型与说明 |
| --- | --- | --- |
| 普通参数 | 必填属性 | 任意拥有型类型或 `'static` 引用；遗漏必填属性在编译期直接报错 |
| `#[prop(default)]` / `#[prop(default = expr)]` | 可选属性 | `bool` 属性额外支持无参 flag（`highlighted`）与条件 setter（`highlightedIf={cond}`） |
| `#[prop(callback)]` | 闭包回调属性 | `Rc<dyn Fn...>` 或 `Box<dyn Fn...>`，调用处可直接传 `impl Fn... + 'static` 闭包 |
| `#[children]` | 默认子节点集合 | `Vec<AnyElement>`、`SmallVec<[AnyElement; N]>` 或 `Option<AnyElement>`（单子节点零堆分配） |
| `#[slot]` | 可选具名插槽 | `Option<AnyElement>`（单个）或 `Vec<AnyElement>`（多个）；可通过同名属性或 `<div slot="name">` 传入 |
| `#[style]` | 样式与 `class` 透传 | `gpui::StyleRefinement`，为生成的 builder 自动实现 `gpui::Styled` |
| `#[context]` | 渲染期 GPUI 上下文 | `&mut Window` 或 `&mut App`，由 GPUI 渲染时注入，调用方无需作为属性传递 |

无后缀数值默认值会按声明的基础数值类型推断（如 `#[prop(default = 7)] value: u32`、`#[prop(default = 7.0)] ratio: f32`），带后缀数值与字符串默认值（如 `SharedString` 的 `"ready"`）保留 `Into` 转换。暂不支持 `async` / `unsafe` 函数或解构参数。原函数名会成为无参 builder 构造函数（`Badge().label("Inbox")`），并原生支持 `<ui::Badge ... />` 模块路径标签。

## 结构体组件与弃用提示

命名结构体使用相同的 prop 注解，实现 `RenderOnce` 并派生 `gpui::IntoElement`：

```rust
#[component]
#[derive(gpui::IntoElement)]
struct Panel {
    title: gpui::SharedString,
    #[prop(default)] compact: bool,
    #[children] children: Vec<gpui::AnyElement>,
}
impl gpui::RenderOnce for Panel {
    fn render(self, _: &mut gpui::Window, _: &mut gpui::App) -> impl gpui::IntoElement {
        div().child(self.title).children(self.children)
    }
}
// rsx! { <Panel title="Inbox" compact><span>{"Hello"}</span></Panel> }
```

在 `#[component]` 结构体或函数上添加 `#[deprecated(note = "use NewPanel")]`，
即可在 `<Panel ...>` 与 `Panel()` 调用处提示弃用；生成代码内部不会重复报警。
