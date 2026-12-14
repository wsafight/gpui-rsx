---
title: 最佳实践
description: 组织视图、明确状态更新，并为 class 和元素身份选择合适的写法。
---

当视图变长时，可以从下面几种写法开始整理。[事故响应控制台](/gpui-rsx/zh-cn/examples/incident-console/)展示了这些做法如何用于一个可运行的应用。

## 按工作流组织视图

当 render 方法不再容易读懂时，把可复用的界面提取到方法或小型 builder 中：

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

优先按真实概念拆分，例如 header、sidebar、row、editor、status panel。不要把每个小元素都拆成方法。

## 保持类型可预测

GPUI-RSX 生成的是普通 Rust 表达式，所以 Rust 类型规则仍然生效。渲染辅助方法建议返回 `impl IntoElement`：

```rust
fn render_item(&self, item: &Item) -> impl IntoElement {
    rsx! {
        <li class="flex items-center gap-2">
            {item.name.as_str()}
        </li>
    }
}
```

当分支类型不好统一时，用共同父元素包住分支输出：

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

## 常见写法

- [借用数据与虚拟列表](/gpui-rsx/zh-cn/guides/lists/)
- [分离事件处理和条件样式](/gpui-rsx/zh-cn/guides/view-state/)

## 调试宏展开

本地预览可以使用 `rsx_expand!`：

```rust
let preview = gpui_rsx::rsx_expand! {
    <div class="flex gap-4 bg-blue-500" />
};
```

完整类型检查和编译器诊断仍然以 `cargo check` 或仓库 demo 检查为准：

```bash
cargo check --manifest-path demo/Cargo.toml --bins --locked
```

## 避免这些模式

避免单个超大的 RSX block。扫读困难时，按 UI 概念拆分。

避免只为了子节点传值而 clone。优先使用 `as_str()`、引用或小的渲染辅助方法。

避免把 `key` 当作通用列表标记。只有元素需要生成有状态 ID 时，`key` 才会生效。

避免依赖 GPUI 无法表达的 Tailwind variant，例如 `md:` 断点或 `dark:`。状态 variant（`hover:`、`active:`、`focus:`、group variant）已支持；其余情况使用 GPUI 方法、`when` 或显式状态。
