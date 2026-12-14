---
title: 循环与条件渲染
description: 用 `for` 生成重复元素。切换整段视图时用 Rust 分支，只改变一个方法调用时用 `when`。
---

用 `for` 生成重复元素。切换整段视图时用 Rust 分支，只改变一个方法调用时用 `when`。

## For 循环

使用 `{for pattern in iter { ... }}` 渲染迭代器：

```rust
rsx! {
    <ul>
        {for (index, item) in items.iter().enumerate() {
            <li>{format!("{}: {}", index, item.name)}</li>
        }}
    </ul>
}
```

如果循环体里包含有状态元素，需要添加 `key={...}` 或 `id={...}`。详见 [ID 与 Key](/gpui-rsx/zh-cn/usage/ids/)。

## 条件渲染

子节点中可以使用 Rust 表达式：

```rust
rsx! {
    <div>
        {if let Some(user) = &self.user {
            rsx! { <span>{user.name.as_str()}</span> }
        } else {
            rsx! { <span>{"Guest"}</span> }
        }}
    </div>
}
```

使用 `when` 条件转换当前正在构建的元素：

```rust
rsx! {
    <div
        class="px-4 py-2"
        when={(active, |el| el.bg(rgb(0x3b82f6)).text_color(rgb(0xffffff)))}
    >
        {"Status"}
    </div>
}
```

当条件值是 `Option` 时使用 `whenSome`：

```rust
rsx! {
    <div whenSome={(custom_width, |el, width| el.w(px(width)))} />
}
```

使用 `whenClass` 应用条件静态 class：

```rust
rsx! {
    <div
        class="px-2"
        whenClass={(active, "bg-neutral-900 text-white")}
        whenClass={(!active, "text-neutral-600")}
    />
}
```

`whenClass` 的 class 必须是字符串字面量，并且会拒绝 `overflow-scroll` 这类有状态 class。涉及 ID 语义时请使用 `when`。

循环里有交互控件时，参阅 [ID 与 Key](/gpui-rsx/zh-cn/usage/ids/)。
