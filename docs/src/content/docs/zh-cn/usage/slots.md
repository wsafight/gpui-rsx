---
title: 具名插槽与样式透传
description: 以对话框为例，分别接收正文和底部操作区，再把外部的 `class` 应用到根元素。
---

以对话框为例，分别接收正文和底部操作区，再把外部的 `class` 应用到根元素。

结合 `#[slot]` 与 `#[style]`，可以编写支持外层 `class` 与多区域插槽的可复用容器组件：

```rust
#[component]
fn Dialog(
    title: SharedString,
    #[style] style: StyleRefinement,
    #[slot] footer: Option<AnyElement>,
    #[children] body: Vec<AnyElement>,
) -> impl IntoElement {
    let mut root = div().flex().flex_col().gap_3();
    *root.style() = style;
    rsx! {
        <div base={root}>
            <h2 class="text-lg font-bold">{title}</h2>
            <div class="flex-1">{...body}</div>
            {if let Some(footer) = footer { footer } else { div().into_any_element() }}
        </div>
    }
}

let modal = rsx! {
    <Dialog title="确认删除" class="p-16 rounded-lg bg-white">
        <p>{"删除后无法恢复。"}</p>
        <div slot="footer" class="flex justify-end gap-8">
            <Button("confirm") label="确认" />
        </div>
    </Dialog>
};
```

## 子节点如何分配

- `#[children]` 收集没有指定插槽的正文。
- `slot="footer"` 将整个元素传给可选的底部插槽。
- `#[style]` 为组件实现 `Styled`。先把样式写到根元素，再用 `base` 复用它。
