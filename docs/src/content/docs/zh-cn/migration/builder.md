---
title: 改写 GPUI 链式调用
description: 对照元素、子节点、事件、列表和条件渲染的写法，逐步把手写 GPUI 换成 RSX。
---

对照元素、子节点、事件、列表和条件渲染的写法，逐步把手写 GPUI 换成 RSX。

GPUI-RSX 可以渐进采用。手写 GPUI builder 和 RSX 输出都是普通 GPUI 元素，可以共存。

## 元素和属性

迁移前：

```rust
div()
    .flex()
    .flex_col()
    .gap(px(16.0))
    .bg(rgb(0x3b82f6))
```

迁移后：

```rust
rsx! {
    <div class="flex flex-col gap-[16px] bg-blue-500" />
}
```

如果源码里已经有类型化的 Rust 值，使用直接属性：

```rust
rsx! {
    <div w={px(width)} bg={self.background_color()} />
}
```

## 子节点

迁移前：

```rust
div()
    .child("Hello")
    .child(div().child("World"))
    .child(button().child("Click"))
```

迁移后：

```rust
rsx! {
    <div>
        "Hello"
        <span>{"World"}</span>
        <button>{"Click"}</button>
    </div>
}
```

## 事件

迁移前：

```rust
button()
    .on_click(cx.listener(|view, _event, _window, cx| {
        view.count += 1;
        cx.notify();
    }))
    .child("Click")
```

迁移后：

```rust
rsx! {
    <button onClick={cx.listener(|view, _event, _window, cx| {
        view.count += 1;
        cx.notify();
    })}>
        {"Click"}
    </button>
}
```

## 列表

迁移前：

```rust
let mut list = div().flex().flex_col();

for item in &self.items {
    list = list.child(div().child(item.name.clone()));
}

list
```

迁移后：

```rust
rsx! {
    <div class="flex flex-col">
        {for item in &self.items {
            <div>{item.name.as_str()}</div>
        }}
    </div>
}
```

如果行是有状态元素，添加 `key={...}`：

```rust
rsx! {
    <div class="flex flex-col">
        {for item in &self.items {
            <button key={item.id} onClick={handler}>
                {item.name.as_str()}
            </button>
        }}
    </div>
}
```

## 条件渲染

子节点不同，用 Rust 条件：

```rust
rsx! {
    <div>
        {if show_message {
            rsx! { <span>{"Message visible"}</span> }
        } else {
            rsx! { <span>{"Message hidden"}</span> }
        }}
    </div>
}
```

同一个元素只需要可选 builder 调用时，用 `when`：

```rust
rsx! {
    <div when={(show_message, |el| el.child("Message visible"))} />
}
```
