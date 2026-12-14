---
title: 性能优化
description: GPUI-RSX 如何展开、哪些路径会产生运行时工作，以及如何保持 render 轻量。
---

静态标记在编译期生成 GPUI builder 调用；运行时开销主要来自其中的表达式、集合、动态 class 和状态更新。先测量这些路径，再决定如何调整视图。

## 哪一步变慢了？

- [Class 展开与运行时匹配](/gpui-rsx/zh-cn/performance/classes/)：区分直接展开的方法调用和运行时匹配，判断何时需要在整个 crate 内共享匹配器。
- [减少渲染开销](/gpui-rsx/zh-cn/performance/render/)：检查每次渲染产生的分配、重复通知和 ID 生成开销。
- [测量构建耗时](/gpui-rsx/zh-cn/performance/builds/)：分别测量空目录构建、无改动重建和修改视图后的构建。
- [宏展开与编辑器基准](/gpui-rsx/zh-cn/performance/benchmarks/)：这些历史数据只反映特定版本的单项耗时，不能用来推算完整应用的构建时间。
- [原生列表采样](/gpui-rsx/zh-cn/performance/native/)：在事故响应控制台中测量滚动和选择事件时实际构建的行数。
- [开发重载耗时](/gpui-rsx/zh-cn/performance/reload/)：测量从检测到修改到重启后首次渲染的时间。重启应用会重置状态。

## 心智模型

静态 RSX 会在宏执行期间展开：

```rust
rsx! {
    <div class="flex gap-4 bg-blue-500">
        {"Hello"}
    </div>
}
```

生成的表达式类似普通 GPUI builder 链：

```rust
div()
    .flex()
    .gap(px(4.0))
    .bg(rgb(0x3b82f6))
    .child("Hello")
```

静态标签、属性、class 字符串、颜色和很多布局工具类都会在应用运行前解析完成。

## 查看生成代码

使用 `rsx_expand!` 检查 class 是否保持静态，还是进入了动态 matcher：

```rust
let preview = gpui_rsx::rsx_expand! {
    <div class={if active { "flex gap-4" } else { "block" }} />
};
```

完整类型验证仍以 `cargo check` 为准。
