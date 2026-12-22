---
title: API 参考
description: GPUI-RSX 全部宏、元素构造规则、属性别名、有状态 ID 触发条件与返回值形态速查表。
---

本页汇总 **GPUI-RSX** 的所有宏入口、构造规则、属性映射与返回值形态，方便开发时快速查阅。完整用法与示例请参阅[语法参考](/gpui-rsx/zh-cn/usage/syntax/)和[可运行示例](/gpui-rsx/zh-cn/examples/demos/)。

## 宏一览

```rust
use gpui_rsx::{
    component, rsx, rsx_expand, rsx_fragment, rsx_listener, rsx_permissive,
    rsx_runtime, rsx_strict, rsx_tw, rsx_update,
};
```

| 宏 | 行为说明 |
| --- | --- |
| `rsx!` | 默认宽松模式 RSX 宏（默认像素刻度，除非通过配置覆盖）。 |
| `rsx_strict!` | 不支持的静态 class 直接编译报错；不支持的动态 token 默认 panic，除非提供 `onUnknownClass`。 |
| `rsx_permissive!` | 显式选择宽松模式，同时保留当前配置的间距刻度。 |
| `rsx_tw!` | 启用 Tailwind 的 4px 数值间距刻度（`gap-4` → `16px`）。 |
| `rsx_fragment!` | 始终返回 `Vec<gpui::AnyElement>`，适用于混合类型的多个根节点。 |
| `rsx_expand!` | 返回展开后的 GPUI builder 代码字符串，用于调试查看（不执行类型检查）。 |
| `rsx_runtime!` | 在 crate 根部生成共享动态 class 辅助函数；需配合 `[options] dynamic-runtime = "rsx_runtime"`（[性能优化](/gpui-rsx/zh-cn/guides/performance/)）。 |
| `rsx_listener!` | 包装 `cx.listener(...)`；`notify` 形式在闭包正常返回后自动调用 `cx.notify()`（[事件监听器](/gpui-rsx/zh-cn/usage/events/#事件监听器)）。 |
| `rsx_update!` | 执行同步 `FnOnce` 状态更新，正常返回后调用 `cx.notify()` 并保留返回值（[显式状态更新](/gpui-rsx/zh-cn/usage/events/#显式状态更新)）。 |
| `#[component]` | 为具名字段结构体或同步函数生成强类型 Props 与 builder（[组件](/gpui-rsx/zh-cn/usage/components/)）。 |

> 生成的 GPUI 路径默认为 `::gpui`。若项目改名了 GPUI 依赖，可在 `rsx.toml` 中配置 `[options] gpui-path`（详见[兼容性](/gpui-rsx/zh-cn/compatibility/#已有依赖别名)）。

## 元素构造规则

| RSX 标签 | 生成的构造函数 |
| --- | --- |
| `div`、`span`、`section`、`article`、`header`、`footer`、`main`、`nav`、`aside` | `div()` |
| `h1`–`h6`、`p`、`label`、`a` | `div()` |
| `button`、`input`、`textarea`、`select`、`form` | `div()` |
| `ul`、`ol`、`li` | `div()` |
| `svg` | `svg()` |
| `img src={source}` 或 `img source={source}` | `img(source)` |
| `canvas prepaint={a} paint={b}` | `canvas(a, b)` |
| `uniform_list count={n} render={f}` | `uniform_list(id_or_auto, n, f)` |
| `MyComponent` / `ui::TaskCard` | `MyComponent()` / `ui::TaskCard()` |
| `Button("id")` / `Tab()` | `Button::new("id")` / `Tab::new()` |
| `widget("a", 1)` | `widget("a", 1)` |
| 任意带 `base={expr}` 的标签 | `expr` |

## 属性展开规则

| RSX 写法 | 展开形式 |
| --- | --- |
| `<div flex />` | `.flex()` |
| `<div gap={px(4.0)} />` | `.gap(px(4.0))` |
| `<div class="flex gap-4" />` | 编译期静态 class 方法链 |
| `<div class={["flex", cond && "gap-4"]} />` | 编译期条件方法链 |
| `<div class={classes} />` | 运行时 `StyleRefinement` 匹配器 |
| `<div visible={cond} />` | `.visible()` 或 `.invisible()` |
| `<img grayscale />` / `<uniform_list yFlipped ... />` | `.grayscale(true)` / `.y_flipped(true)` |
| `<Button("id") />` / `<Button base={Button::new("id")} />` | 以 `Button::new("id")` 作为方法链起点 |
| `<div slot="header">...</div>`（组件内部） | 在父组件 builder 上调用 `.header(div()...)` |
| `<button key={id} onClick={h} />` | 生成组合 `.id(...)` + `.on_click(h)` |

`id`、`key` 与 `base` 属于宏级属性：`id` 会生成 `.id(...)`，`key` 和 `base` 仅由宏消费。

**未发布：** `rsx/conflicting-attribute` 指向第二个冲突属性。`id`、`key`、`base`、`slot` 和 `onUnknownClass` 各自只能写一次。`base` 与原生构造参数不能混用，例如 `<img base={image()} />` 和 `<img src={load()} />` 二选一。`src` 与 `source` 是同一参数的别名，`count`、`itemCount` 与 `item_count` 也是如此。`whenClass` 仍可重复使用。

## 驼峰属性别名映射

| RSX 属性 | GPUI 方法 |
| --- | --- |
| `onClick` / `onHover` | `on_click` / `on_hover` |
| `onMouseDown` / `onMouseUp` / `onMouseMove` | `on_mouse_down` / `on_mouse_up` / `on_mouse_move` |
| `onDrag` / `onDrop` | `on_drag` / `on_drop` |
| `onKeyDown` / `onKeyUp` | `on_key_down` / `on_key_up` |
| `captureKeyDown` / `captureKeyUp` | `capture_key_down` / `capture_key_up` |
| `backgroundColor` / `textColor` | `bg` / `text_color` |
| `fontSize` / `fontWeight` / `lineHeight` | `text_size` / `font_weight` / `line_height` |
| `minWidth` / `maxWidth` | `min_w` / `max_w` |
| `minHeight` / `maxHeight` | `min_h` / `max_h` |
| `gapX` / `gapY` | `gap_x` / `gap_y` |
| `overflowScroll` / `overflowXScroll` / `overflowYScroll` | `overflow_scroll` / `overflow_x_scroll` / `overflow_y_scroll` |
| `trackScroll` | `track_scroll` |
| `groupHover` / `groupActive` | `group_hover` / `group_active` |
| `tabIndex` / `tabStop` | `tab_index` / `tab_stop` |

多参数方法使用元组传值：

```rust
rsx! {
    <div
        onMouseDown={(MouseButton::Left, handler)}
        onDrag={(drag_value, build_drag)}
    />
}
```

> `groupDragOver` / `group_drag_over` 不作为属性提供，因为 GPUI 需要显式指定拖拽负载泛型参数。请通过 `when` 或 `base` 直接调用 `group_drag_over::<YourType>(...)`。

## 条件属性

| 属性 | 写法 | 展开逻辑 |
| --- | --- | --- |
| `when` | `when={(condition, |el| ...)}` | `.when(condition, closure)` |
| `whenSome` | `whenSome={(option, |el, val| ...)}` | `.when_some(option, closure)` |
| `whenClass` | `whenClass={(condition, "class list")}` | `.when(condition, |el| el...)` |

`whenClass` 仅接受字符串字面量，并拒绝有状态滚动类。

`hoverClass`、`focusClass` 和 `activeClass` 只接受普通样式类。请把 `hover:bg-red-500` 等变体以及 `group`、`group/row` 等元素类写在 `class` 中。

## Class 支持速览

| 类别 | 示例 |
| --- | --- |
| 布局 | `flex`、`flex-col`、`grid`、`hidden`、`absolute`、`relative` |
| 对齐 | `items-center`、`justify-between`、`content-stretch`、`self-center` |
| 间距 | `gap-4`、`gap-x-2`、`p-4`、`px-2`、`m-4`、`mt-2`、`-m-2` |
| 尺寸 | `w-full`、`w-64`、`w-[280px]`、`w-[37.5%]`、`w-6/24` |
| 颜色 | `bg-blue-500`、`text-white`、`border-gray-300`、`bg-[#ff0000]` |
| 排版 | `text-sm`、`text-2xl`、`font-bold`、`text-center`、`truncate`、`text-ellipsis-start`、`text-ellipsis-middle` |
| 边框 | `border`、`border-t`、`border-2`、`rounded-md`、`rounded-full` |
| 其他 | `cursor-pointer`、`debug-outline`、`shadow-md`、`opacity-50`、`col-span-full` |

数值工具类默认使用直接像素语义（`w-64` → `w(px(64.0))`）。

## 有状态 ID 触发条件

出现以下任意属性或静态滚动类时，宏会自动注入 `.id(...)`：

| 类别 | 名称 |
| --- | --- |
| 事件 | `onClick`、`onHover`、`onDrag`、`onAuxClick`、`onA11yAction` |
| 交互状态 | `active`、`activeClass`、`groupActive`、`focusable`、`tooltip`、`hoverableTooltip`、`tooltipShowDelay`、`anchorScroll`、`trackScroll`、`restrictScrollToAxis`、`externalDragPayload` |
| 无障碍 | `role`、`accessibilityId`、`ariaLabel`、`ariaDescription`、`ariaKeyShortcuts`、`ariaActiveDescendant`、`a11ySyntheticChildren` 及其他 `aria*` 属性 |
| 滚动类 | `overflow-scroll`、`overflow-x-scroll`、`overflow-y-scroll` |

在 `{for ...}` 循环内，有状态元素必须提供 `id={...}` 或 `key={...}`。`groupHover`、`scrollbarWidth` 以及鼠标离开/压感/捏合监听器**不会**注入有状态 ID。

如果字面量 `key="same"` 会使自动 ID 在循环中重复，工具会提示 `rsx/constant-loop-key`。请改用 `key={item.id}` 等每项稳定且唯一的值。

## 返回值形态

| RSX 宏体 | 生成的返回表达式 |
| --- | --- |
| 单元素 | 具体 GPUI 元素表达式 |
| Fragment `<>...</>` | `vec![...]`（包含 `{for ...}` 或 `{...spread}` 时为 `Vec<AnyElement>`） |
| 嵌套 Fragment | 直接展平加入外层元素、Fragment 或循环 |
| 子节点表达式 `{expr}` | `.child(expr)` |
| 展开子节点 `{...iter}` | `.children(iter)` |
| `if` / `match` 子节点 | 按分支结构展开为 `.when(...)` 或 `.child(...)` |
| `{for ...}` 子节点 | 收集循环迭代项并调用 `.children(...)` |
