---
title: 读懂计数器示例
description: 从计数器的标签、属性和事件处理入手，看 RSX 如何调用 GPUI。
---

从计数器的标签、属性和事件处理入手，看 RSX 如何调用 GPUI。

## 读懂示例

- **控件：** 小写的 `button`、`input`、`form` 都是 GPUI 容器，没有浏览器表单行为。原生控件请使用[组件语法](/gpui-rsx/zh-cn/usage/components/)，例如 `<Button("save") label="保存" primary />`。
- **间距：** `gap-4` 默认表示 `4px`。改用 `rsx_tw!` 或在 [`rsx.toml`](/gpui-rsx/zh-cn/guides/theming/) 中启用 4px 刻度后，`gap-4` 表示 `16px`。

## 元素与文本子节点

每个标签都会展开为 GPUI builder 链，你可以在标签内自由混写字符串字面量与 Rust 表达式：

```rust
rsx! {
    <div>
        "Count: "
        {self.count.to_string()}
    </div>
}
// 编译期展开为：
// div().child("Count: ").child(self.count.to_string())
```

## 标志、值属性与驼峰别名

| RSX 写法 | 展开结果 | 适用场景 |
| --- | --- | --- |
| `<div flex flex_col rounded_md />` | `.flex().flex_col().rounded_md()` | 无参布尔标志方法 |
| `<div gap={px(16.0)} bg={rgb(0x3b82f6)} />` | `.gap(px(16.0)).bg(rgb(0x3b82f6))` | 强类型 Rust 数值与主题色 |
| `<button onClick={handler} textColor={rgb(0xffffff)} />` | `.on_click(handler).text_color(...)` | 用驼峰别名映射 GPUI 的下划线方法 |

## 静态与条件 `class`

宏在编译期解析各个分支中的静态 class。运行时，视图仍会根据 `selected` 和 `disabled` 的值选择样式：

```rust
rsx! {
    <div
        class={[
            "flex items-center p-8 rounded-md",
            if selected { "bg-blue-500 text-white" } else { "bg-gray-100" },
            disabled && "opacity-50",
        ]}
        w={px(self.sidebar_width)}
        bg={cx.theme().background}
    >
        {label.as_str()}
    </div>
}
```

当 `class` 字符串在运行时动态拼接（`class={row_class}`）时，宏会生成紧凑的 `StyleRefinement` 匹配器。动态字符串不支持 `hover:` / `active:` 等状态变体与带状态的滚动类，完整边界请阅读 [Class 处理](/gpui-rsx/zh-cn/usage/class/)。

## 交互控件与带 `key` 的列表

- **组件构造：** 用括号直传构造参数（`<Button("save") ... />` → `Button::new("save")`）。
- **事件更新：** 使用 `rsx_listener!(cx, notify, |view, _, _, _| { ... })` 自动在状态变更后触发重绘，也可以继续手写 `cx.listener(...)`。
- **循环列表：** 在 `{for ...}` 中渲染带交互状态的元素时，务必提供 `key={...}` 维持稳定身份。数百行以上的等高列表请直接使用 `<uniform_list>`。

```rust
rsx! {
    <ul>
        {for task in &self.tasks {
            <li key={task.id} onClick={handler}>
                {task.title.as_str()}
            </li>
        }}
    </ul>
}
```

完整项目的创建和运行步骤见[快速开始](/gpui-rsx/zh-cn/getting-started/)。
