---
title: ID 与 Key
description: 理解 GPUI-RSX 的自动 ID 机制、循环中的 key 约束，以及何时需要显式指定 id。
---

每当元素使用点击、焦点、提示框或滚动等有状态能力时，GPUI 都需要一个元素身份（`.id(...)`）。**GPUI-RSX** 会为静态标记自动生成确定性 ID——你只需在循环中提供 `key`，或在需要跨源码编辑保持身份稳定时指定显式 `id`。

## 速查决策表

| 场景 | 推荐写法 | 原因 |
| --- | --- | --- |
| 普通布局与样式（`<div class="flex p-4">`） | 无需指定 | 无状态元素不需要 ID |
| 循环外的单个交互元素 | 无需指定（自动 ID） | 宏根据文件路径与行列号生成确定性 ID |
| `{for ...}` 内的有状态元素 | `key={item.id}` 或 `id={...}` | 在重排或更新时区分重复行 |
| 同一个辅助函数被多次调用 | 显式 `id={...}` 或不同父级 ID | 避免同一 GPUI 作用域内出现重复自动 ID |
| 身份需在源码行号变动后保持稳定 | 显式 `id="save-button"` | 自动 ID 前缀包含源码位置 |

## 自动 ID

在循环外部，带状态的属性或静态滚动类会自动触发基于调用位置的 ID 注入：

```rust
rsx! {
    <button onClick={handler}>{"点击"}</button>
}

rsx! {
    <div class="overflow-y-scroll">{"可滚动内容"}</div>
}
```

### 哪些属性/类会触发自动 ID？

- **有状态属性：** `onClick`、`onHover`、`onDrag`、`onAuxClick`、`onA11yAction`、`active`、`activeClass`、`groupActive`、`tooltip`、`tooltipShowDelay`、`focusable`、`role`、`accessibilityId`、`ariaLabel`、`ariaDescription`、`ariaKeyShortcuts`、`ariaActiveDescendant`、`a11ySyntheticChildren`、`ariaNumericValueStep`、`ariaValue`、`ariaPlaceholder`、`overflowScroll`、`overflowXScroll`、`overflowYScroll`、`restrictScrollToAxis`、`trackScroll`、`externalDragPayload`。
- **静态滚动类：** `overflow-scroll`、`overflow-x-scroll`、`overflow-y-scroll`。

> **不触发 ID 的属性：** `hover`、`hoverClass`、`focus`、`focusClass`、`group`、`groupHover`、`scrollbarWidth`、`onMouseDown`、`onMouseExit`、`onMousePressure`、`captureMousePressure`、`onPinch`、`capturePinch`、`captureKeyDown`。

:::note[`accessibilityId` 不等于 GPUI 的 `.id()`]
`accessibilityId` 用于向辅助技术暴露节点标识，不会替代 GPUI 的元素身份 `.id(...)`；宏仍会在调用 `.accessibility_id(...)` 前自动注入 GPUI ID。使用 `ariaActiveDescendant` 和 `a11ySyntheticChildren` 时，请同时设置合适的 `role`。
:::

### 组件标签上的自动 ID 规则

对于组件标签（如 `<ui::card onClick={handler} />`）与 `base={...}` 表达式，自动 ID 注入取决于返回类型：

- 同时实现 `gpui::InteractiveElement` 和 `gpui::Element` 的返回值（例如返回 `Div` 的函数）会自动注入 ID。
- 组件构造器（如 `#[component]` 或 `gpui-component` 的 `Button`）保留自身的事件 setter，不会强行插入 `.id()`。
- 若返回泛型或不透明类型隐藏了 `Element` 约束，请显式传入 `id={...}`，或在构造器内部直接调用有状态方法。

## 循环中的 Key

在 `{for ...}` 中渲染带有状态属性或滚动类的元素时，**必须**提供 `key={...}` 或彼此区分的 `id={...}`，否则编译直接报错：

```rust
rsx! {
    <div>
        {for task in &self.tasks {
            <button key={task.id} onClick={handler} class="flex items-center gap-2">
                {task.title.clone()}
            </button>
        }}
    </div>
}
```

- `key` 仅由宏消费，永远不会生成 `.key(...)` 方法调用。
- `key="row"` 这样的字面量会使每次循环生成同一个自动 ID，宏和工具会发出警告（`rsx/constant-loop-key`）。请改用 `key={row.id}`。显式 `id` 优先。编辑器补全缺失的 `key` 时会插入 `todo!` 占位符，运行前请替换为真实值。
- 如果元素本身不含任何有状态属性（如 `<div key={task.id} class="flex">`），`key` 会被忽略，保持普通无状态元素。
- 即使组件构造器最终不需要注入 ID，只要在循环中使用了有状态属性名，宏仍会要求提供 `key` 或 `id`（因为宏在 Rust 类型解析前执行循环安全检查）。

### 不同 Key 类型的性能对比

| Key 表达式 | 生成的 ID 形态 | 内存开销 |
| --- | --- | --- |
| 字符串字面量（`key="toolbar"`） | `concat!(...)` 静态 `&str` | 零分配 |
| 64 位以内的值类型整数（`u64`、`usize`、`i32` 等） | GPUI `(&'static str, u64)` 元组 ID | 零分配 |
| `u128` / `i128`、借用引用、泛型 `T: Display` | 格式化字符串回退 | 每次渲染分配字符串 |

:::tip[大型列表建议]
优先使用值类型整数作为 key（如 `key={task.id}`，`id: u64` 或 `usize`），可避免每次渲染格式化和分配字符串。宏对 key 表达式仅借用求值一次，因此 `String` 类型 key 不会被移动所有权。
:::

## 显式 ID

显式 `id` 的优先级始终高于 `key` 和自动 ID：

```rust
rsx! {
    <button id="save-button" key={task.id} onClick={handler}>
        {"保存"}
    </button>
}
```

以下场景建议始终使用显式 `id`：
- 需要在源码行号调整或重构后仍保持同一元素身份。
- 包含有状态 RSX 的辅助函数会在同一父作用域内被多次调用。
