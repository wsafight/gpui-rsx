---
title: 减少渲染开销
description: 检查每次渲染产生的分配、重复通知和 ID 生成开销。
---

检查每次渲染产生的分配、重复通知和 ID 生成开销。

## 避免 Render 循环里的分配

Render 可能频繁执行。每次 render 的分配都应当是有意的：

```rust
rsx! {
    <ul>
        {for item in &self.items {
            <li>{item.name.as_str()}</li>
        }}
    </ul>
}
```

除非确实需要，避免在循环里 clone 大字符串或重复构造格式化 class 名。

为可见文本做少量 `format!` 是正常的：

```rust
rsx! {
    <span>{format!("Count: {}", self.count)}</span>
}
```

重复标签优先使用借用字符串或预先计算好的显示文本。

## 合并状态通知

状态更新通常应只触发一次 render 通知：

```rust
onClick={cx.listener(|view, _, _window, cx| {
    view.count += 1;
    view.last_update = Instant::now();
    view.recompute_summary();
    cx.notify();
})}
```

避免每改一个字段就调用一次 `cx.notify()`。

## 理解 ID 和 Key 的成本

只有需要 GPUI 有状态身份的元素才会生成自动 ID。常见触发项包括 `onClick`、`onHover`、
`onDrag`、`onAuxClick`、`onA11yAction`、`active`、`activeClass`、`groupActive`、
`tooltip`、`hoverableTooltip`、`tooltipShowDelay`、`focusable`、`role`、`aria*`、
`trackScroll`、`overflowScroll`、`overflowXScroll`、`overflowYScroll` 和静态
`overflow-scroll` class 变体。

`hover`、`hoverClass`、`focus`、`focusClass`、`group`、`groupHover` 和 `scrollbarWidth`
走样式 refinement 路径，本身不会触发自动 ID 注入。

普通布局元素不会因为带了 `key={...}` 就变成有状态元素：

```rust
rsx! {
    <div key={task.id} class="flex items-center">
        {task.title.as_str()}
    </div>
}
```

上面的 `key` 会被忽略，因为元素不需要 ID。循环里的重复有状态元素才需要添加 `key`：

```rust
rsx! {
    <button key={task.id} onClick={handler}>
        {task.title.as_str()}
    </button>
}
```

字面量 key 使用 `concat!`。具体类型的动态整数（不超过 64 位，含 `usize` / `isize`）
使用 GPUI 的 `(&'static str, u64)` ID，无需格式化或分配字符串。其他 `Display` 值保留
字符串格式化路径，`u128` / `i128` 也走此路径以避免截断。整数引用和泛型 `T: Display`
也可能走格式化路径。表达式借用求值一次，不会移动 String key；大型有状态列表优先
使用 `key={task.id}` 这样的整数值。

## 保持 RSX Block 易读

很大的宏输入会增加编译期工作，也会让编译错误更难定位。按真实 UI 概念拆分视图：

```rust
fn render_sidebar(&self) -> impl IntoElement {
    rsx! {
        <aside class="flex flex-col w-[280px] min-w-[280px] border-r border-gray-200">
            {self.render_sidebar_header()}
            {self.render_project_list()}
        </aside>
    }
}
```

这主要是可维护性优化，也能让增量修改更小。
