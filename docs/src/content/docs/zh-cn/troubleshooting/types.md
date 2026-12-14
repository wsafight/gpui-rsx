---
title: Rust 类型与所有权
description: 处理 `IntoElement` 约束、移出 `self` 的值和 Fragment 类型冲突。
---

处理 `IntoElement` 约束、移出 `self` 的值和 Fragment 类型冲突。

## `IntoElement` 未实现

子节点必须是有效 GPUI child。显式处理 `Option`：

```rust
rsx! {
    <div>{self.optional_text.as_deref().unwrap_or("")}</div>
}
```

或做条件渲染：

```rust
rsx! {
    <div>
        {if let Some(text) = &self.optional_text {
            rsx! { <span>{text.as_str()}</span> }
        } else {
            rsx! { <span /> }
        }}
    </div>
}
```

## 无法从 `self` 中 move

使用引用迭代：

```rust
rsx! {
    <ul>
        {for item in &self.items {
            <li>{item.name.as_str()}</li>
        }}
    </ul>
}
```

## Fragment 根元素类型混合

Fragment 会展开为 `vec![...]`。如果根元素具体类型不同，包一层共同父元素或做类型擦除：

```rust
rsx! {
    <div>
        {self.render_header()}
        {self.render_custom_button()}
    </div>
}
```
