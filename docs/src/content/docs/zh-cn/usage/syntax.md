---
title: 语法参考
description: 元素、属性、子节点、Fragment、条件渲染和特殊 GPUI 标签。
---

从 `div` 开始写一个 GPUI 元素。要在原生窗口里试这些写法，可以运行[示例集](/gpui-rsx/zh-cn/examples/demos/)里的 `syntax_gallery`。

## 元素

RSX 元素使用 HTML-like 结构：

```rust
rsx! {
    <tag attr value={expr}>
        {child_expr}
    </tag>
}
```

常见 HTML-like 标签会映射为 `div()`，因为 GPUI 并没有浏览器 DOM 节点：

| 分组 | 标签 |
| --- | --- |
| 结构 | `div`, `span`, `section`, `article`, `header`, `footer`, `main`, `nav`, `aside` |
| 文本 | `h1`, `h2`, `h3`, `h4`, `h5`, `h6`, `p`, `label`, `a` |
| 表单 | `button`, `input`, `textarea`, `select`, `form` |
| 列表 | `ul`, `ol`, `li` |

这些名称不提供 HTML 语义：`<input />` 不能直接编辑文本，`<button />` 不会自动获得
组件库的键盘和焦点行为，`<form>` 不会提交数据。`styled` 只添加默认样式。
需要控件时，请显式使用组件构造函数，见[组件](/gpui-rsx/zh-cn/usage/components/)。

无子节点时，自闭合和成对标签等价：

```rust
rsx! { <div flex /> }
rsx! { <div flex></div> }
```

## 特殊标签

部分标签会直接使用 GPUI 构造器：

| RSX | 生成的构造器 |
| --- | --- |
| `<svg src={path} />` | `svg().path(path)` |
| `<svg src={path} timedTransformation={(anim, transform)} />` | `svg().path(path).with_timed_transformation(anim, transform)` |
| `<img src={source} />` | `img(source)` |
| `<img source={source} />` | `img(source)` |
| `<canvas prepaint={prepaint} paint={paint} />` | `canvas(prepaint, paint)` |
| `<uniform_list count={n} render={render} />` | `uniform_list(auto_id, n, render)` |
| `<uniform_list id="rows" count={n} render={render} />` | `uniform_list("rows", n, render)` |

`img` 必须提供 `src` 或 `source`。`canvas` 必须同时提供 `prepaint` 和 `paint`。`uniform_list` 必须提供 `count`（或 `itemCount` / `item_count`）与 `render`；在 `{for ...}` 循环内使用时须提供 `id` 或 `key`。

## 按用途查语法

- **组织视图**：[属性与别名](/gpui-rsx/zh-cn/usage/attributes/)、[子节点与 Fragment](/gpui-rsx/zh-cn/usage/children/)、[循环与条件渲染](/gpui-rsx/zh-cn/usage/control-flow/)
- **处理交互**：[事件与状态更新](/gpui-rsx/zh-cn/usage/events/)、[ID 与 Key](/gpui-rsx/zh-cn/usage/ids/)
- **复用组件**：[组件构造与复用](/gpui-rsx/zh-cn/usage/components/)、[定义函数和结构体组件](/gpui-rsx/zh-cn/usage/define-components/)、[具名插槽与样式透传](/gpui-rsx/zh-cn/usage/slots/)、[回调、可选属性与泛型](/gpui-rsx/zh-cn/usage/props/)
- **设置外观**：[Class 写法](/gpui-rsx/zh-cn/usage/class/)、[主题令牌](/gpui-rsx/zh-cn/guides/theming/)
