---
title: ID 缺失或变化
description: 找出循环中需要稳定 `key` 或显式 `id` 的元素。
---

找出循环中需要稳定 `key` 或显式 `id` 的元素。

## 循环中的有状态元素缺少 `id` 或 `key`

重复的有状态元素需要唯一 ID：

```rust
// 错误
rsx! {
    <ul>
        {for item in &self.items {
            <li onClick={handler}>{item.name.as_str()}</li>
        }}
    </ul>
}

// 正确
rsx! {
    <ul>
        {for item in &self.items {
            <li key={item.id} onClick={handler}>{item.name.as_str()}</li>
        }}
    </ul>
}
```

`key` 只在元素需要 ID 时生效。普通布局行上的 `key` 会被忽略。

## 重构后自动 ID 变化

自动 ID 包含文件、行号和列号。身份必须在移动源码后仍保持稳定时，使用显式 `id`：

```rust
rsx! {
    <button id="settings-save" onClick={handler}>
        {"Save"}
    </button>
}
```
