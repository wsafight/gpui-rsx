---
title: 工具类与间距刻度
description: 查找布局工具类，确认长度、分数和负值的含义，再决定是否调整间距刻度。
---

查找布局工具类，确认长度、分数和负值的含义，再决定是否调整间距刻度。

## 支持的工具类家族

| 类别 | 示例 |
| --- | --- |
| 布局 | `flex`、`flex-col`、`flex-row`、`flex-wrap`、`grid`、`hidden`、`absolute`、`relative`、grow/shrink |
| 对齐 | `items-*`、`justify-*`、`content-*`、`self-*` |
| 间距 | `gap-*`、`gap-x-*`、`gap-y-*`、`p-*`、`px-*`、`m-*`、方向变体与负间距（`-m-4`、`-mt-1.5`） |
| 尺寸 | `w-*`、`h-*`、`size-*`、`min-*`、`max-*`、`*-full`、`*-auto`、百分比、分数、任意长度 |
| 颜色 | 完整 Tailwind 色板（`slate`..`rose` `50`–`950`、`black`、`white`）、`#hex`、`rgb(...)`、`rgba(...)` |
| 排版 | 字号、字重、对齐、装饰、`truncate`、空白处理、行数截断 |
| 边框 | 宽度、单边宽度、颜色、`rounded-*`、虚线边框 |
| 其他 | 光标样式、`debug-outline`、阴影、透明度、网格跨列（`col-span-full`） |

## 长度语义与间距刻度

默认采用**直接像素语义**：`w-64 gap-4` 展开为 `.w(px(64.0)).gap(px(4.0))`。

- 若希望使用 **Tailwind 的 4px 刻度**（`gap-4` → `16px`），可按块使用 `rsx_tw!`、启用 Cargo feature `tailwind-scale`，或在 `rsx.toml` 中设置 `[options] spacing-scale = "tailwind"`。
- 任意长度（`w-[280px]`、`h-[18rem]`、`max-w-[37.5%]`）与分数（`w-6/24`）始终保持声明值。
- `gap-[10%]` 等百分比间距会被拒绝，因为 GPUI 间距 API 要求确定长度。

## 负值工具类

GPUI 提供 `*_neg_*` 预设的间距与尺寸族支持前导负号（`-m-2`、`-mt-1.5`、`-ml-[13px]`、`hover:-gap-1`）：

| 负值族 | GPUI 布局实际效果 |
| --- | --- |
| `-m-*`、`-mx-*`、`-my-*`、`-mt-*`、`-ml-*` | 元素与后续兄弟向负方向偏移，形成重叠效果 |
| `-mb-*`、`-mr-*` | 沿主轴将下一个兄弟元素拉近 |
| `-gap-*`、`-gap-x-*`、`-gap-y-*` | 沿对应轴缩小兄弟间距 |
| `-p-*`、`-px-*`、`-py-*`、`-pt-*`、`-pl-*` | 内容向外偏移超出容器边界 |
| `-w-*`、`-h-*`、`-size-*`、`-max-w-*`、`-max-h-*` | 被 GPUI 钳制为 `0`（编译期发出警告） |
| `-min-w-*`、`-min-h-*` | 被 GPUI 忽略（编译期发出警告） |

`-auto`、`-full`、`rounded-*` 与 `leading-*` 不支持取负。像 `-mt-px` 这类预设值仅在静态字面量中支持，动态匹配器不解析 `px` / `0p5` 等预设名。

[切换间距刻度并保留原有布局](/gpui-rsx/zh-cn/migration/spacing/)
