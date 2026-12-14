---
title: 事件处理与条件样式
description: 把业务处理放进方法，让视图根据状态选择样式或子节点。
---

把业务处理放进方法，让视图根据状态选择样式或子节点。

## 不把复杂事件逻辑塞进标记

很小的 listener 可以内联。真正的业务逻辑建议移到命名方法里：

```rust
impl MyView {
    fn handle_submit(&mut self, _event: &ClickEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if self.validate() {
            self.submit(cx);
            cx.notify();
        }
    }
}

rsx! {
    <button onClick={cx.listener(Self::handle_submit)}>
        {"Submit"}
    </button>
}
```

相关状态修改应合并后只调用一次 `cx.notify()`：

```rust
onClick={cx.listener(|view, _, _window, cx| {
    view.count += 1;
    view.last_update = Instant::now();
    view.recompute_summary();
    cx.notify();
})}
```

## 有意识地选择条件形式

子节点结构不同，用 Rust `if` 或 `match`：

```rust
rsx! {
    <div>
        {if self.items.is_empty() {
            rsx! { <p class="text-gray-500">{"No items"}</p> }
        } else {
            self.render_items()
        }}
    </div>
}
```

同一个元素只需要可选 builder 调用时，用 `when`：

```rust
rsx! {
    <div
        class="px-4 py-2"
        when={(self.has_error, |el| el.bg(rgb(0xfef2f2)).text_color(rgb(0xb91c1c)))}
    >
        {message.as_str()}
    </div>
}
```

条件值是 `Option` 时使用 `whenSome`：

```rust
rsx! {
    <div whenSome={(self.max_width, |el, width| el.max_w(px(width)))} />
}
```

## 按稳定性选择样式方式

根据值的动态程度，优先选择最简单的编译期写法：

| 场景 | 推荐写法 | 开销 |
| --- | --- | --- |
| 固定的布局与配色 | `class="flex flex-col gap-4 p-4"` | 编译期展开 |
| 按状态切换已知工具类组合 | `class={["flex p-8", selected && "bg-blue-500 text-white"]}` 或 `whenClass` | 编译期展开 |
| 已是 Rust 表达式的尺寸或颜色 | `w={px(self.sidebar_width)}` 或 `bg={cx.theme().background}` | 编译期展开 |
| 按条件调用任意 GPUI builder 方法 | `when={(cond, \|el\| ...)}` / `whenSome` | 编译期展开 |
| 运行时外部组装的 class 字符串 | `class={runtime_string}` | 运行时 `StyleRefinement` 匹配 |

稳定结构使用字面量 class：

```rust
rsx! {
    <div class="flex flex-col gap-4 p-4 bg-white border border-gray-200 rounded-md" />
}
```

少量静态状态变体使用组合式数组或 `whenClass`：

```rust
rsx! {
    <button
        class={[
            "px-8 py-4 rounded-md",
            if selected { "bg-blue-500 text-white" } else { "bg-gray-100 text-gray-900" },
            disabled && "opacity-50",
        ]}
    >
        {label.as_str()}
    </button>
}
```

值本来就是 Rust 表达式时，用直接属性：

```rust
rsx! {
    <aside class="min-w-0 border-r border-gray-200" w={px(self.sidebar_width)} />
}
```

只有 class 字符串确实需要运行时外部组装时，再使用动态 `class={expr}`，并保持字符串短且可预测。
