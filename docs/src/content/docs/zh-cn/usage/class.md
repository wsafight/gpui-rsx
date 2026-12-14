---
title: Class 处理
description: 比较静态字面量、条件数组和运行时动态 class。
---

`class` 属性将类 Tailwind 工具类映射为原生 GPUI builder 方法。只要样式在编译期已知，请优先使用静态字面量或条件字面量数组，让所有样式在**编译期零开销展开**。

## 三种 `class` 写法对比

| 写法 | 示例 | 展开时机 | 适用场景 |
| --- | --- | --- | --- |
| **静态字面量** | `class="flex items-center gap-4 p-4"` | 编译期（零开销） | 固定布局、颜色、状态变体、`rsx.toml` 令牌 |
| **条件字面量数组 / 分支** | `class={["flex", active && "bg-blue-500"]}` | 编译期（零开销） | 依据 Rust 布尔值或枚举切换样式 |
| **运行时动态表达式** | `class={format!("w-[{}px]", width)}` | 运行时（`StyleRefinement` 匹配器） | 运行时外部拼接的动态样式字符串 |

:::tip[已有 Rust 数值或主题色？]
不要用 `format!` 拼成 class 字符串，直接通过原生属性传入（如 `w={px(width)}`、`bg={cx.theme().colors.background}`），可完全跳过运行时解析。
:::

## 静态 Class

静态字符串字面量在编译期直接展开为 GPUI 方法调用链：

```rust
rsx! {
    <div class="flex items-center gap-2 px-4 py-2 rounded-md" />
}
// 编译期展开为：
// div().flex().items_center().gap(px(2.0)).px(px(4.0)).py(px(2.0)).rounded_md()
```

### 宽松模式 vs 严格模式

- **宽松模式（`rsx!`、`rsx_permissive!`）：** 不支持的静态 class 产生编译警告（拼写相近时会附带建议）。未知的标识符风格 class 会警告并透传为 GPUI 方法；但纯 CSS 族（`z-*`、`space-x-*`、`space-y-*`、`divide-*`、`transition*`、`duration-*`、`ease-*`、`delay-*`、`animate-*`）始终警告并忽略。非法任意值（如 `w-[oops]`）仍直接报错。
- **严格模式（`rsx_strict!`）：** 所有不支持的静态 class 均作为编译错误处理。调用第三方扩展方法（如 `h_flex`）请使用显式标志属性（`<div h_flex />`）或 `base={...}`。

## 编译期条件 Class

只要叶子节点都是字符串字面量，`if`、`match` 与 `clsx` 风格数组都会在**编译期展开为条件方法链**，不会生成运行时字符串解析器：

```rust
rsx! {
    <div class={[
        "flex items-center p-2 rounded-md",
        if active { "bg-blue-500 text-white" } else { "bg-gray-100 text-gray-900" },
        disabled && "opacity-50",
        selected.then_some("border-1 border-blue-600"),
        (compact, "gap-2"),
    ]} />
}
```

> **注意：** 如果先把条件表达式赋给局部变量 `let cls = ...;` 再传给 `class={cls}`，宏会将其视为动态字符串。请将条件直接写在 `class={...}` 内以保留编译期优化。

[状态变体](/gpui-rsx/zh-cn/usage/state-classes/)、[工具类与间距刻度](/gpui-rsx/zh-cn/usage/utilities/)

## 动态 Class

当 class 字符串在运行时组装（`class={row_class}`）时，宏会生成紧凑的 `StyleRefinement` 匹配器：

```rust
let class_name = format!("w-[{}px] bg-{}", width, tone);
rsx! { <div class={class_name} /> }
```

- **宽松模式：** 忽略未知动态 token；在 debug 构建中每个调用点仅输出一次警告（启用 `dynamic-class-report` feature 后汇总到进程退出时报告）。
- **严格模式：** 遇到未知动态 token 默认 panic，可通过 `onUnknownClass={|class: &str| ...}` 自定义处理。

### 静态与动态能力对比矩阵

| 能力 | 静态 class | 动态 class |
| --- | --- | --- |
| 布局与对齐 | 支持 | 支持常用子集 |
| 数值间距与尺寸 | 支持 | 支持 |
| 任意长度（`w-[280px]`、`max-w-[40%]`） | 支持 | 支持 |
| 分数尺寸（`w-6/24`、`w-1/2`） | 支持 | 支持 |
| 完整 Tailwind 色板 + hex / RGB / RGBA | 支持 | 支持 |
| 静态 `rsx.toml` 令牌（十六进制颜色、`[radius]`、`[spacing]`、`[opacity]`） | 支持 | 支持 |
| 渲染期 `rsx.toml` `{ expr = "cx..." }` 令牌 | 支持 | 不支持 |
| 静态有状态滚动类（`overflow-y-scroll`） | 支持（自动 ID） | 不支持 |
| 状态变体（`hover:`、`focus:`、`active:`、`group-*`） | 支持 | 不支持 |
| 响应式 / `dark:` 前缀 | 警告 / 严格报错 | 调试报告 / 严格 panic |

## 宏入口选择

错误策略与间距刻度相互独立：

| 宏 | 错误策略 | 间距刻度 |
| --- | --- | --- |
| `rsx!` | 宽松模式 | 像素（或遵循 `rsx.toml` / feature） |
| `rsx_strict!` | 严格编译报错 | 像素（或遵循 `rsx.toml` / feature） |
| `rsx_permissive!` | 显式宽松模式 | 像素（或遵循 `rsx.toml` / feature） |
| `rsx_tw!` | 宽松模式 | Tailwind 4px 刻度 |
| `rsx_expand!` | 输出展开代码字符串（不做类型检查） | 像素（或遵循 `rsx.toml` / feature） |

需要“严格检查 + Tailwind 刻度”时，将 `rsx_strict!` 与 `tailwind-scale` feature 或 `[options] spacing-scale = "tailwind"` 组合使用即可。

更多渲染热路径优化与共享运行时数据请参阅[性能优化](/gpui-rsx/zh-cn/guides/performance/)。
