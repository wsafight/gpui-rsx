---
title: 主题与设计令牌
description: 在 rsx.toml 中集中管理颜色、间距、圆角、字号、透明度、阴影与 crate 级宏选项。
---

在 crate 的 `Cargo.toml` 同级目录放置 `rsx.toml`，即可统一管理全项目的设计令牌与宏默认选项。静态 `class` 字面量会在编译期解析令牌并直接展开为原生 GPUI builder 调用，没有任何运行时查表开销。

## 1. 定义设计令牌

从一份精简的令牌配置开始：

```toml title="rsx.toml"
[colors]
brand = "#2563eb"

[radius]
card = "12px"

[spacing]
gutter = "18px"

[text-size]
body = "14px"

[line-height]
body = "20px"

[opacity]
muted = "60%"
```

在静态 `class` 中直接使用这些语义名称：

```rust
rsx! {
    <div class="flex flex-col gap-gutter p-gutter rounded-card">
        <h1 class="text-brand font-bold">{"项目概览"}</h1>
        <p class="text-size-body leading-body opacity-muted">
            {"跨视图共享统一的视觉词表。"}
        </p>
    </div>
}
```

### 令牌到 GPUI 方法的映射

| `rsx.toml` 分组 | 示例工具类 | 展开后的 GPUI 方法 |
| --- | --- | --- |
| `colors` | `bg-brand`、`text-brand`、`border-brand` | `.bg()`、`.text_color()`、`.border_color()` |
| `radius` | `rounded-card` | `.rounded()` |
| `spacing` | `p-gutter`、`gap-gutter` | `.p()`、`.gap()` 及各方向变体 |
| `text-size` | `text-size-body` | `.text_size()` |
| `line-height` | `leading-body` | `.line_height()` |
| `opacity` | `opacity-muted` | `.opacity()` |
| `shadow` | `shadow-card` | `.shadow()` |

**未发布：** `leading-body` 优先读取 `[line-height]`，找不到时才读取 `[spacing]`。
即使两个分区都定义了 `body`，`p-body` 和 `gap-body` 仍使用 `[spacing]`。

> **校验规则：** 长度值必须带显式单位（如 `"12px"`）；透明度支持带引号的小数（`"0.6"`）或百分比（`"60%"`）。重复键、非法值或冲突的 `text-size-*` 会在校验阶段直接报错。

## 2. 跟随应用主题（`gpui-component` 预设）

启用内置的 `gpui-component` 预设后，可直接获得 `bg-background`、`text-foreground`、`bg-primary` 等语义类：

```toml title="rsx.toml"
[options]
preset = "gpui-component"
# context = "cx"  # 默认值；若渲染上下文变量名不同可在此修改
```

在宏展开处导入 `ActiveTheme` 并确保 `cx` 在作用域内：

```rust
use gpui::component::ActiveTheme as _;
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::rsx;

// 在 Render::render 中（包含 cx: &mut Context<Self>）：
rsx! {
    <div class="bg-background text-foreground p-[24px]">
        {"自动响应当前激活的应用主题。"}
    </div>
}
```

预设会生成类似 `cx.theme().colors.background` 的表达式。若在 `[colors]` 中定义了同名令牌，自定义值会覆盖预设项；十六进制字面量始终表示固定颜色。组件接入方式请参阅 [gpui-component 集成](/gpui-rsx/zh-cn/guides/gpui-component/)。

## 3. Rust 表达式令牌与阴影

任意令牌都可以通过 `{ expr = "..." }` 在渲染时求值一段 Rust 表达式：

```toml title="rsx.toml"
[colors]
surface = { expr = "cx.theme().colors.background" }

[shadow]
card = { expr = "vec![BoxShadow::new(px(0.0), px(1.0), hsla(0.0, 0.0, 0.0, 0.2))]" }
```

使用时直接写 `class="bg-surface shadow-card"`。表达式中引用的所有标识符（如 `BoxShadow`、`px`、`hsla`、`cx`）必须在宏展开作用域内可见。

:::note[静态 / 动态与预览支持范围]
- **静态字面量与条件数组：** 完整支持静态值令牌、`{ expr = "..." }` 表达式令牌以及状态变体（`hover:`、`active:`）。
- **动态 `class={expr}` 字符串：** 支持静态字面量令牌（`[colors]` 十六进制、`[radius]`、`[spacing]`、`[opacity]` 等），**不支持**渲染期 `{ expr = "..." }` 表达式令牌。
- **浏览器预览与编辑器色块：** 会直接展示静态令牌值，不会执行任意 Rust 表达式。
:::

## 4. 检查与诊断配置

安装 [`cargo-rsx`](/gpui-rsx/zh-cn/guides/tooling/) 后，可在终端快速校验并追踪任意令牌的展开结果：

```sh
cargo rsx theme check --manifest-path demo/Cargo.toml
cargo rsx theme list --manifest-path demo/Cargo.toml
cargo rsx theme explain hover:opacity-muted --manifest-path demo/Cargo.toml
```

三条命令均支持 `--json` 输出（校验失败退出码为 `1`，用法错误为 `2`）。编辑器 LSP 复用同一套配置解析器。

## 5. Crate 级 `[options]` 配置

除 `preset` 外，`rsx.toml` 还支持集中配置三项 crate 级宏选项：

```toml title="rsx.toml"
[options]
preset = "gpui-component"
spacing-scale = "tailwind"      # 开启 4px 间距刻度（gap-4 -> 16px）
dynamic-runtime = "rsx_runtime" # 在多处动态 class 间共享运行时匹配器
gpui-path = "::engine"          # 可选：覆盖默认的 ::gpui 路径
```

- **`spacing-scale = "tailwind"`：** 将数值间距/尺寸从 1px 切换为 Tailwind 的 4px 刻度；带显式单位的值（`gap-[14px]`）与命名令牌（`gap-gutter`）不受影响。切换现有项目前请先阅读[间距迁移指南](/gpui-rsx/zh-cn/migration/spacing/#间距刻度状态前缀与组件迁移)。
- **`dynamic-runtime = "rsx_runtime"`：** 配合 crate 根部的 `gpui_rsx::rsx_runtime!();` 复用动态 class 匹配器，降低编译体积。详见[性能优化](/gpui-rsx/zh-cn/performance/classes/#共享动态-class-runtime)。
- **`gpui-path`：** 当项目把 GPUI 命名为其他别名或通过 `crate::ui` 重导出时覆盖默认 `::gpui` 路径。详见[兼容性](/gpui-rsx/zh-cn/compatibility/#已有依赖别名)。
