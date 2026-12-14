---
title: 标签与解析错误
description: 检查闭合标签、子节点表达式和循环体的花括号。
---

检查闭合标签、子节点表达式和循环体的花括号。

## 闭合标签不匹配

错误示例：

```text
Closing tag `</span>` does not match opening tag `<div>`.
```

修正标签嵌套：

```rust
// 错误
rsx! {
    <div>
        <span>{"Text"}</div>
    </span>
}

// 正确
rsx! {
    <div>
        <span>{"Text"}</span>
    </div>
}
```

## 标签或 Fragment 未闭合

补上缺失的闭合标签：

```rust
// 错误
rsx! {
    <div>{"Content"}
}

// 正确
rsx! {
    <div>{"Content"}</div>
}
```

## 子节点 token 不符合预期

裸 ident 不是子节点。表达式需要放在花括号里：

```rust
// 错误
rsx! { <div>count</div> }

// 正确
rsx! { <div>{count}</div> }
```

字符串字面量可以直接写：

```rust
rsx! { <div>"Count"</div> }
```

## For 循环体缺少花括号

循环体必须是花括号包住的 RSX body：

```rust
// 错误
rsx! {
    <ul>
        {for item in items
            <li>{item}</li>
        }
    </ul>
}

// 正确
rsx! {
    <ul>
        {for item in items {
            <li>{item}</li>
        }}
    </ul>
}
```
