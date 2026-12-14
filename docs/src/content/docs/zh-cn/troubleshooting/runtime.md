---
title: 事件与界面更新
description: 界面不刷新或点击没有反应时，检查通知、回调和样式覆盖顺序。
---

界面不刷新或点击没有反应时，检查通知、回调和样式覆盖顺序。

## UI 没有更新

修改 view 状态后调用一次 `cx.notify()`：

```rust
onClick={cx.listener(|view, _, _window, cx| {
    view.count += 1;
    cx.notify();
})}
```

同时确认 `render` 返回的是 `rsx!` 表达式，末尾不要加分号：

```rust
fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
    rsx! { <div>{"Content"}</div> }
}
```

## 事件没有触发

检查 handler 签名是否符合对应 GPUI 方法要求。重复的有状态事件目标还需要 `key` 或显式 `id`。

## `groupDragOver` 被拒绝

`groupDragOver` 不作为 RSX 属性暴露，因为 GPUI 需要在调用点明确拖拽数据类型：

```rust
// 错误
rsx! {
    <div groupDragOver={("items", |style| style.opacity(0.75))} />
}
```

通过 `when` 或 `base` 直接调用 GPUI，这样可以显式写出类型参数：

```rust
rsx! {
    <div
        when={(drag_enabled, |el| {
            el.group_drag_over::<MyDragData>("items", |style| style.opacity(0.75))
        })}
    />
}
```

## 样式没有生效

使用 `rsx_expand!` 查看生成的方法：

```rust
let preview = gpui_rsx::rsx_expand! {
    <div class="flex gap-4 bg-blue-500" />
};
```

注意 GPUI-RSX 不是 Tailwind CSS。`hover:bg-blue-500` 这类状态 variant 会映射为 GPUI 的 `.hover(...)`，但 `md:`、`dark:` 等响应式与媒体 variant 在 GPUI 中没有对应能力，请自行计算条件并使用 `when`。
