---
title: 迁移样式
description: 切换到 Tailwind 刻度时先保持像素尺寸不变，再核对状态前缀和组件属性。
---

切换到 Tailwind 刻度时先保持像素尺寸不变，再核对状态前缀和组件属性。

## 间距刻度、状态前缀与组件迁移

数值间距和尺寸默认仍按像素解释：`gap-4` 是 4px。使用 `rsx_tw!`、开启 Cargo
feature `tailwind-scale`，或在 crate 的 `Cargo.toml` 旁创建 `rsx.toml`，即可切换为
Tailwind 的每单位 4px：

```toml
[options]
spacing-scale = "tailwind"
```

| Class | 默认 | Tailwind 刻度 |
| --- | --- | --- |
| `gap-4` | 4px | 16px |
| `p-2.5` | 2.5px | 10px |
| `w-64` | 64px | 256px |
| `gap-[14px]` | 14px | 14px |

切换时要保持布局不变，可改成显式像素（`gap-4` → `gap-[4px]`），或将数值除以四
（`gap-4` → `gap-1`）。检查静态字面量、条件分支和动态字符串。类型化属性
（`gap={px(4.0)}`）、分数、任意值、颜色、透明度及 GPUI 预设（`rounded-md`、
`border-2`）不受刻度影响。库项目建议用 crate 局部的 `rsx.toml`，因为 Cargo feature
会在整个依赖图中合并。

主题使用数字间距键时，请在执行 `--write` 前检查预览。0.15.0 的 CLI 可能把主题键当成数字改写，也可能将数字误转为主题引用。

**未发布：** 切换刻度前先执行 `cargo rsx migrate`。命令会按文件读取主题。例如 `[spacing]` 中定义了
`4 = "30px"` 时，`p-4` 和 `hover:p-4` 保留原来的主题引用，`gap-16` 则改写为
`gap-[16px]`，避免误用 30px。检查预览后加 `--write` 执行，最后切换刻度。
集成迁移器的工具可将解析后的 `ClassMode` 传给 `format::migrate_rust_with_mode`。

静态 class 支持 `hover:`、`focus:`、`focus-visible:`、`active:`、`group-hover:` 和
`group-active:`，也支持具名 group。有状态的前缀会自动注入 ID，循环内需要稳定 key 或显式的唯一 ID。
响应式和 `dark:` 前缀在宽松模式下警告，严格模式下报错。动态字符串支持[静态主题令牌](/gpui-rsx/zh-cn/guides/theming/)，
但不支持状态前缀和 `{ expr = "..." }` 表达式令牌。
使用 `onUnknownClass={|class: &str| ...}` 可替换严格模式默认的 panic；
`dynamic-class-report` feature 会将 debug 提示汇总到进程退出时输出。

`#[component]` 为具名字段结构体生成 props builder。普通字段必填，
`#[prop(default)]` / `#[prop(default = expr)]` 可选，`#[children]` 字段收集子节点。
第三方组件仍可使用 `base={...}` 传入构造器。

`rsx.toml` 中的 `[colors]`、`[radius]`、`[spacing]` 定义主题令牌。
`[options] preset = "gpui-component"` 可复用语义颜色；使用时导入主题扩展 trait，
并确保 `cx` 在作用域内。`{ expr = "cx.theme().colors.background" }` 在渲染时读取当前主题，
十六进制颜色字面量则保持固定。

[用 CLI 预览间距迁移](/gpui-rsx/zh-cn/tooling/convert/)
