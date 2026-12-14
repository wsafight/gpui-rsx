---
title: 子节点与 Fragment
description: 单个值放在花括号内，集合用展开语法，多个并列元素用 Fragment。
---

单个值放在花括号内，集合用展开语法，多个并列元素用 Fragment。

## 子节点

字符串字面量可以直接作为子节点：

```rust
rsx! { <div>"Hello"</div> }
```

Rust 表达式需要放在花括号中：

```rust
rsx! {
    <div>
        {format!("Count: {}", self.count)}
        {self.render_footer()}
    </div>
}
```

嵌套元素会生成 `.child(...)`：

```rust
rsx! {
    <section>
        <h1 styled>{"Title"}</h1>
        <p>{"Body"}</p>
    </section>
}
```

已有 iterable 可以用 spread 子节点：

```rust
rsx! {
    <div>
        {...rows}
    </div>
}
```

## Fragment

Fragment 可以返回多个根元素：

```rust
rsx! {
    <>
        <div>{"First"}</div>
        <div>{"Second"}</div>
    </>
}
```

Fragment 会展开为 `vec![...]`。如果根元素具体类型不同，通常需要 `into_any_element()` 或包一层共同父元素。根 Fragment 中包含 `for` 循环或 `{...spread}` 时，会展开为 `Vec<AnyElement>`，元素顺序保持不变。

需要混合不同根元素类型时，使用始终返回 `Vec<gpui::AnyElement>` 的 `rsx_fragment!`：

```rust
let parts = gpui_rsx::rsx_fragment! {
    <>
        <div />
        <div id="stateful" />
    </>
};
rsx! { <div>{...parts}</div> }
```

它沿用 `rsx!` 的间距刻度与项目配置。单根元素返回只有一项的向量，空 Fragment 返回空向量。
普通 `rsx!` Fragment 继续保留原来的具体元素类型。

Fragment 也可以嵌套：

```rust
rsx! {
    <div>
        <><span>{"First"}</span><span>{"Second"}</span></>
        {for item in items {
            <><span>{item.name.clone()}</span><span>{"Details"}</span></>
        }}
    </div>
}
```

嵌套分组按顺序直接添加子节点，不增加包装元素或额外的运行时向量，支持空分组。
循环内的 stateful 后代仍需提供 `key` 或 `id`；格式化保留分组，诊断和预览会遍历其中内容。
