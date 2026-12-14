---
title: 悬停、聚焦与按下样式
description: 用状态前缀或独立属性为元素添加交互样式。
---

用状态前缀或独立属性为元素添加交互样式。

## 状态变体与状态 Class 属性

静态字面量支持内联状态前缀：`hover:`、`focus:`、`focus-visible:`、`active:`、`group-hover:` 与 `group-active:`（含命名组，如 `group-hover/menu:`）。

也可以将状态样式拆分到独立属性中，提升长标签的可读性：

```rust
rsx! {
    <button
        class="px-4 py-2 rounded-md bg-blue-500 text-white"
        hoverClass="bg-blue-600"
        focusClass="border-blue-500"
        activeClass="opacity-75"
    />
}
```

- `hoverClass`、`focusClass`、`activeClass` 仅接受字符串字面量，且拒绝需要元素级状态的类（如 `overflow-scroll`、`debug-outline`）。
- `active:` 与 `activeClass` 会自动注入 GPUI ID（因为 GPUI 的 `active` 钩子是有状态的）；`hoverClass` 与 `focusClass` 不注入 ID。

## 样式没有生效时

状态变体要写在静态字符串里。遇到状态样式报错时，对照[Class 错误示例](/gpui-rsx/zh-cn/troubleshooting/classes/)检查。
