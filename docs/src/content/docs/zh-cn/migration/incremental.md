---
title: 逐步引入 RSX
description: 保留现有视图，每次只把一个局部界面迁入 `rsx!`。
---

保留现有视图，每次只把一个局部界面迁入 `rsx!`。

## 渐进迁移计划

1. 在一个 view module 中添加 `gpui_rsx::rsx` import。
2. 先转换小的静态子树。
3. 静态结构通过编译后，再转换列表和重复行。
4. 只给需要有状态 ID 的重复元素添加 `key={...}`。
5. 每个有意义的步骤后运行 `cargo check`。

混合写法是可以接受的：

```rust
rsx! {
    <div>
        {self.legacy_gpui_builder()}
        <section class="flex flex-col gap-4">
            {self.render_new_rsx_panel()}
        </section>
    </div>
}
```

## 常见迁移模式

| 手写 GPUI | GPUI-RSX |
| --- | --- |
| `div().child("Hello")` | `rsx! { <div>{"Hello"}</div> }` |
| `div().child(format!("Count: {count}"))` | `rsx! { <div>{format!("Count: {count}")}</div> }` |
| `.w(px(200.0)).h(px(100.0))` | `<div w={px(200.0)} h={px(100.0)} />` |
| `.flex().gap(px(4.0))` | `<div class="flex gap-4" />` |
| 带参数的 builder 构造器 | `<Button base={Button::new("id")} />` |

[对照改写前后的代码](/gpui-rsx/zh-cn/migration/builder/)
