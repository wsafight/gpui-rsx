# GPUI-RSX

[English](./README.md) | 简体中文

[![CI](https://github.com/wsafight/gpui-rsx/actions/workflows/ci.yml/badge.svg)](https://github.com/wsafight/gpui-rsx/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/wsafight/gpui-rsx/branch/main/graph/badge.svg)](https://codecov.io/gh/wsafight/gpui-rsx)
[![Crates.io](https://img.shields.io/crates/v/gpui-rsx.svg)](https://crates.io/crates/gpui-rsx)
[![Documentation](https://docs.rs/gpui-rsx/badge.svg)](https://docs.rs/gpui-rsx)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)

用 RSX 标签和 Rust 表达式编写原生 GPUI 桌面界面。宏在编译时把标签展开为 GPUI 方法调用，Rust 负责类型检查。可以从一个视图开始，保留现有组件和事件处理逻辑。

[快速开始](https://wsafight.github.io/gpui-rsx/zh-cn/getting-started/) · [在线体验](https://wsafight.github.io/gpui-rsx/zh-cn/playground/) · [中文文档](https://wsafight.github.io/gpui-rsx/zh-cn/)

[![事故响应控制台，展示 10 万条模拟记录的筛选、虚拟列表及服务指标](./docs/public/incident-console.webp)](https://wsafight.github.io/gpui-rsx/zh-cn/examples/incident-console/)

上图是 [事故响应控制台](./demo/src/bin/incident_console/) 的原生窗口。也可以从[任务列表](./demo/src/bin/task_list.rs)入手，看 `for` 如何生成任务行、`whenClass` 如何为已完成的任务加上删除线。[对照两种写法](https://wsafight.github.io/gpui-rsx/zh-cn/#compare)

## ✨ 核心特性

- **零开销编译期展开** — 标签、布尔标志、值属性以及 `clsx` 风格条件数组（`class={["flex", active && "bg-blue-500"]}`）均在编译期直接展开为 GPUI 方法链。
- **符合直觉的组件与控件写法** — 支持 `<Button("save") label="保存" primary />` 构造简写；`#[component]` 提供编译期必填属性检查、`#[slot]` 具名插槽、`#[style]` 样式透传与 `#[track_caller]` 调用点追踪。
- **原生桌面图元一等支持** — 内置虚拟列表 `<uniform_list>`、`<svg>` 动画、`<canvas>`、`<img>`、循环稳定 `key` 与 `rsx.toml` 设计令牌。
- **开箱即用的工具链** — 提供 `cargo-rsx` CLI（`dev`、`doctor`、`lint`、`fmt`、`migrate`、`convert`、`preview`、`lsp`）、VS Code / Zed 插件与在线 WASM Playground。

> **上手前建议了解的三个约定：**
> - **HTML-like 标签对应 GPUI 容器：** `div`、`span`、`button`、`input` 等标签统一构造 GPUI `div()`，不包含浏览器表单行为；需要交互控件时请使用 `<Button("save") ... />` 等真实组件。
> - **默认像素间距：** `gap-4` 默认表示 `4px`。如需 Tailwind 每单位 4px 刻度（`gap-4` → `16px`），可使用 `rsx_tw!` 或在 `rsx.toml` 中开启。
> - **静态与动态 `class`：** 字符串字面量与条件字面量分支在编译期直接展开；运行时动态字符串使用基于 `StyleRefinement` 的轻量匹配器（详见 [Class 处理](https://wsafight.github.io/gpui-rsx/zh-cn/usage/class/)）。

## 📚 文档资源

- **第一个窗口**：运行[计数器](https://wsafight.github.io/gpui-rsx/zh-cn/examples/counter/)，了解[事件与状态更新](https://wsafight.github.io/gpui-rsx/zh-cn/usage/events/)。
- **组织视图**：查阅[标签语法](https://wsafight.github.io/gpui-rsx/zh-cn/usage/syntax/)、[条件和循环](https://wsafight.github.io/gpui-rsx/zh-cn/usage/control-flow/)、[组件和控件](https://wsafight.github.io/gpui-rsx/zh-cn/usage/components/)。
- **已有项目**：对照 [GPUI Builder 写法](https://wsafight.github.io/gpui-rsx/zh-cn/migration/builder/)，[逐步接入 RSX](https://wsafight.github.io/gpui-rsx/zh-cn/migration/incremental/)。
- **开发与排错**：[配置 VS Code 或 Zed](https://wsafight.github.io/gpui-rsx/zh-cn/tooling/editors/)、[排查常见问题](https://wsafight.github.io/gpui-rsx/zh-cn/guides/troubleshooting/)、[查阅 API](https://wsafight.github.io/gpui-rsx/zh-cn/reference/api/)。
- **参与开发**：[架构指南](./ARCHITECTURE_CN.md)介绍解析、代码生成和测试策略。

首次在本地运行文档站，先按[文档站开发说明](./docs/README.md)安装 Bun 和 WASM 工具链：

```bash
cd docs
bun install --frozen-lockfile
bun run build:wasm
bun run dev
```

## 📦 安装

在你的 `Cargo.toml` 中添加：

```toml
[dependencies]
gpui = { package = "gpui-kit", version = "=1.0.0" }
gpui-rsx = "0.15.0"
```

### GPUI 版本目标

demo 使用 GPUI Kit 1.0.0 及其固定的 `gpui 0.3.0` 快照。Cargo 中的 `gpui`
别名保留了 RSX 展开和 GPUI derive 所需的路径；Kit 统一导出配套的渲染引擎、
平台入口、组件和资源。宏与 core crate 不依赖 GPUI 运行时。

下方矩阵标识完整生成 API 的目标。另有 fixture 针对官方 `gpui = "=0.2.2"` 验证特定
回归行为，但不验证其全部 API。其他组合需独立验证；宏不依赖 GPUI 运行时，不代表
生成代码兼容任意 GPUI 版本。

通过 `gpui::component` 导入组件，在打开窗口前调用 `gpui::init(cx)`，使用
`gpui::open_window(...)` 挂载 Kit 的根视图。应用应提交 lockfile，并随 Kit 一起
更新配套快照。已有 Zed Git 应用请阅读[迁移指南](https://wsafight.github.io/gpui-rsx/zh-cn/guides/migration/)。

<!-- gpui-rsx:compat:start -->
### 已验证的兼容版本

| GPUI-RSX | GPUI Kit | GPUI snapshot | Component |
| --- | --- | --- | --- |
| `0.15.0` | `1.0.0` | `gpui@0.3.0` | `gpui-component@1.0.0` |

此矩阵来自 demo/Cargo.lock。Kit 统一提供 GPUI、组件和资源；以下 Cargo 别名保留 RSX 展开所需的 gpui:: 路径。请提交应用的 lockfile。

```toml
[dependencies]
gpui = { package = "gpui-kit", version = "=1.0.0" }
gpui-rsx = "0.15.0"
```
<!-- gpui-rsx:compat:end -->

## 运行最小示例

在仓库根目录运行下面的命令，启动的就是这段代码：

```sh
cargo +1.100.1 run --manifest-path demo/Cargo.toml --bin starter --locked
```

[示例源码](./demo/src/bin/starter.rs)使用 Kit 的原生 `Button` 和 `rsx_listener!` 处理点击，CI 会编译这段代码。新建应用时，采用安装章节的依赖配置，再将此文件复制为 `src/main.rs`。构建前请先安装对应平台的[原生依赖](./demo/README.md)。

```rust
use gpui::component::{
    ActiveTheme as _,
    button::{Button, ButtonVariants as _},
};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::{rsx, rsx_listener};

#[derive(Default)]
struct CounterView {
    count: usize,
}

impl Render for CounterView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        rsx! {
            <div class="size-full flex flex-col gap-[16px] p-[24px]"
                bg={cx.theme().background} text_color={cx.theme().foreground}>
                <h1>{format!("Count: {}", self.count)}</h1>
                <Button("increment") label="Increment" primary
                    onClick={rsx_listener!(cx, notify, |view, _, _, _| {
                        view.count += 1;
                    })} />
            </div>
        }
    }
}

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            gpui::init(cx);
            gpui::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| CounterView::default())
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
```

输入框、列表、布局和多面板应用见[可运行示例](https://wsafight.github.io/gpui-rsx/zh-cn/examples/demos/)。

## 📖 语法指南

### 1. 基本元素

```rust
rsx! {
    <div>{"Hello GPUI"}</div>
}
```

展开为：
```rust
div().child("Hello GPUI")
```

### 2. Fragment（多根节点）

当你需要返回多个元素而不需要外层包装时：

```rust
rsx! {
    <>
        <div>{"第一个"}</div>
        <div>{"第二个"}</div>
        <div>{"第三个"}</div>
    </>
}
```

展开为：
```rust
vec![
    div().child("第一个"),
    div().child("第二个"),
    div().child("第三个"),
]
```

### 3. 属性

#### 布尔属性（Flag）

```rust
rsx! {
    <div flex flex_col />
}
```

展开为：
```rust
div().flex().flex_col()
```

#### 值属性

```rust
rsx! {
    <div gap={px(16.0)} bg={rgb(0xffffff)} />
}
```

展开为：
```rust
div().gap(px(16.0)).bg(rgb(0xffffff))
```

### 4. Class 属性

`class` 属性接受类似 Tailwind 的字符串，展开为多个 GPUI 方法调用：

```rust
rsx! {
    <div class="flex flex-col gap-4 p-4" />
}
```

展开为：
```rust
div().flex().flex_col().gap(px(4.0)).p(px(4.0))
```

> **注意：** `class` 同时支持静态字符串（编译时处理）和动态表达式（运行时解析）。GPUI-RSX 实现的是 Tailwind-like 子集，不是完整 Tailwind CSS 引擎。静态 class 会直接展开为 GPUI builder 调用；动态 class 表达式使用一个很小的运行时 matcher。详见 [FAQ Q5](#q5-可以使用动态-class-值吗)。

#### 刻度、状态前缀、组件与主题

使用 `rsx_tw!` 或 `tailwind-scale` feature 可启用 Tailwind 每单位 4px 的数值刻度：
`gap-4` 变成 16px，`gap-[14px]` 仍是 14px。也可在 `rsx.toml` 的 `[options]` 中设置
`spacing-scale = "tailwind"`，仅影响当前 crate。已有布局请先阅读
[迁移指南](docs/src/content/docs/zh-cn/guides/migration.md)。

```rust
rsx! { <button class="bg-blue-500 hover:bg-blue-600 active:opacity-75" /> }
```

静态字面量支持 `hover:`、`focus:`、`focus-visible:`、`active:`、`group-hover:` 和
`group-active:`。`#[component]` 生成带必填属性检查和 children 的 builder。
`rsx.toml` 支持语义颜色、圆角、间距及 gpui-component 主题预设。完整用法见
[Rust API 文档](https://docs.rs/gpui-rsx)。

提供给代码生成工具的 [语法规范](spec/rsx-spec.json) 和 [提示词模板](spec/prompt.md)
由当前支持表生成，包含 class 白名单与能力边界。

#### 支持的 class 模式

**布局：**
- `flex`, `flex-col`, `flex-row`, `flex-wrap`, `flex-1`, `flex-none`, `flex-auto`
- `flex-grow`, `flex-grow-0`, `flex-grow-1`, `flex-shrink`, `flex-shrink-0`, `flex-shrink-1`
- `min-w-0`, `min-h-0`, `items-center`, `items-start`, `items-end`, `items-stretch`
- `justify-center`, `justify-between`, `justify-around`, `justify-evenly`

**间距**（数值自动转为 `px(n)`）：
- `gap-4` → `.gap(px(4.0))`
- `p-4`, `px-4`, `py-4`, `pt-4`, `pb-4`, `pl-4`, `pr-4`
- `m-4`, `mx-4`, `my-4`, `mt-4`, `mb-4`, `ml-4`, `mr-4`
- 任意间距：`gap-[14px]`, `gap-x-[0.75rem]`, `p-[18px]`, `mx-[1.25rem]`
- 负值间距：`-m-4` → `.m(px(-4.0))`、`-mt-1.5`、`-ml-[13px]`、`-p-1`、`-gap-1`、`-m-px`；静态 class 也支持 `hover:-mt-2` 这类状态前缀。`auto` 与 `full` 不能取负，`rounded-*` / `leading-*` 保持非负。
- 负尺寸被接受，但静态 class 会发出警告：GPUI 将负宽高和负最大尺寸钳制为 0，最终结果仍受其他布局约束影响；负最小尺寸不能提供有用的下限。验证布局和运行时限制见 [Class 处理](https://wsafight.github.io/gpui-rsx/zh-cn/usage/class/)。
- `gap-[10%]` 这类百分比间距会报错，因为 GPUI 间距使用 definite length

**尺寸：**
- 数值尺寸保持项目原有语义：`w-64` → `.w(px(64.0))`, `h-32` → `.h(px(32.0))`
- `w-full`, `h-full`, `size-full`, `aspect-square`
- `w-px`, `h-px`, `w-auto`, `h-auto`, `w-1/2`, `h-1/3`, `size-1/2`
- 任意尺寸：`w-[280px]`, `w-[18rem]`, `w-[37.5%]`, `min-w-[280px]`, `max-w-[32rem]`
- 任意分母的分数尺寸：`w-6/24`, `min-w-1/3`, `size-3/4`

**文本：**
- `text-xs`, `text-sm`, `text-base`, `text-lg`, `text-xl`
- `text-2xl`, `text-3xl`
- `font-thin`, `font-extralight`, `font-light`, `font-normal`, `font-medium`, `font-semibold`, `font-bold`, `font-extrabold`, `font-black`
- `whitespace-normal`, `whitespace-nowrap`, `line-clamp-*`
- `text-ellipsis`, `truncate`, `no-underline`
- `text-decoration-solid`, `text-decoration-wavy`, `text-decoration-0/1/2/4/8`

**对齐：**
- `content-normal`, `content-center`, `content-start`, `content-end`, `content-between`, `content-around`, `content-evenly`, `content-stretch`
- `self-start`, `self-end`, `self-flex-start`, `self-flex-end`, `self-center`, `self-baseline`, `self-stretch`

**边框：**
- `border` → `.border_1()`
- `border-2` → `.border_2()`, `border-4` → `.border_4()`
- `rounded-sm`, `rounded-md`, `rounded-lg`, `rounded-xl`, `rounded-2xl`, `rounded-3xl`, `rounded-full`, `rounded-none`
- 方向圆角类，例如 `rounded-t-lg`, `rounded-b-lg`, `rounded-r-lg`, `rounded-l-lg`

**颜色**（完整 Tailwind 色板）：
- `text-red-500` → `.text_color(rgb(0xef4444))`
- `bg-blue-600` → `.bg(rgb(0x2563eb))`
- `border-green-500` → `.border_color(rgb(0x22c55e))`
- 任意颜色：`bg-[#ff0000]`, `text-[#333]`, `border-[#11223344]`, `bg-[rgb(15,23,42)]`, `text-[rgba(15,23,42,0.8)]`

**效果：**
- `shadow-none`, `shadow-2xs`, `shadow-xs`, `shadow-sm`, `shadow-md`, `shadow-lg`, `shadow-xl`, `shadow-2xl`
- `overflow-hidden`, `overflow-x-hidden`, `overflow-y-hidden`, `overflow-scroll`
- `cursor-pointer`, `cursor-default`, `cursor-text`, `cursor-move`, `cursor-grab`, `cursor-not-allowed`，以及 resize cursor 变体
- `debug-outline` 在 debug 构建中启用 GPUI 调试边框，在 release 构建中为空操作

**Grid 定位：**
- `col-span-*`, `col-start-*`, `col-end-*`, `row-span-*`, `row-start-*`, `row-end-*`
- `col-span-full`, `col-start-auto`, `col-end-auto`, `row-span-full`, `row-start-auto`, `row-end-auto`

**支持的颜色：** slate, gray, zinc, neutral, stone, red, orange, amber, yellow, lime, green, emerald, teal, cyan, sky, blue, indigo, violet, purple, fuchsia, pink, rose（色阶 50-950）+ white, black

### 5. 事件处理

```rust
rsx! {
    <button onClick={cx.listener(|view, _, _window, cx| {
        println!("clicked");
    })}>
        {"Click me"}
    </button>
}
```

修改状态时，可使用 `gpui_rsx::rsx_listener!(cx, notify, |view, _, _, _| { view.count += 1; })`，
保留视图回调的四参签名，并在正常返回后通知，包括提前返回。
普通形式 `rsx_listener!(cx, handler)` 直接调用 `cx.listener(handler)`，由处理器负责通知。

可用 `gpui_rsx::rsx_update!(view, cx, |view, cx| { ... })` 执行同步字段更新，在正常返回后调用 `cx.notify()`，
并返回闭包结果；支持 move 捕获和借用捕获。搭配原生监听器或普通 `rsx_listener!`
形式，明确由一个入口负责通知。每次调用各自添加通知，不会自动合并多次调用。
普通赋值和异步任务仍遵循 GPUI 的显式更新规则。

GPUI 依赖改名时，可在 `rsx.toml` 中配置 `[options] gpui-path = "::engine"`；
生成的组件、ID、事件/更新辅助与默认共享运行时使用该路径。
首次编译后新增配置的追踪需要在使用宏的包的 `build.rs` 中加入
`println!("cargo:rerun-if-changed=rsx.toml");`，demo 已接入。
配置追踪、导入要求和 derive 限制见[兼容性指引](docs/src/content/docs/zh-cn/compatibility.md)。
事件类型标注和鼠标按钮 tuple 写法见语法指南。

支持的事件（camelCase / snake_case）：

| 事件 | 方法 |
|------|------|
| `onClick` / `on_click` | `.on_click(handler)` |
| `onMouseDown` / `on_mouse_down` | `.on_mouse_down(button, handler)` |
| `onMouseUp` / `on_mouse_up` | `.on_mouse_up(button, handler)` |
| `onMouseMove` / `on_mouse_move` | `.on_mouse_move(handler)` |
| `onMouseDownOut` / `on_mouse_down_out` | `.on_mouse_down_out(handler)` |
| `onMouseUpOut` / `on_mouse_up_out` | `.on_mouse_up_out(button, handler)` |
| `onAnyMouseDown` / `on_any_mouse_down` | `.on_any_mouse_down(handler)` |
| `onAnyMouseUp` / `on_any_mouse_up` | `.on_any_mouse_up(handler)` |
| `onKeyDown` / `on_key_down` | `.on_key_down(handler)` |
| `onKeyUp` / `on_key_up` | `.on_key_up(handler)` |
| `onModifiersChanged` / `on_modifiers_changed` | `.on_modifiers_changed(handler)` |
| `onHover` / `on_hover` | `.on_hover(handler)` |
| `onScrollWheel` / `on_scroll_wheel` | `.on_scroll_wheel(handler)` |
| `onDrag` / `on_drag` | `.on_drag(value, constructor)` |
| `onDragMove` / `on_drag_move` | `.on_drag_move(handler)` |
| `onDrop` / `on_drop` | `.on_drop(handler)` |
| `onAction` / `on_action` | `.on_action(handler)` |
| `onBoxedAction` / `on_boxed_action` | `.on_boxed_action(action, handler)` |
| `captureAnyMouseDown` / `capture_any_mouse_down` | `.capture_any_mouse_down(handler)` |
| `captureAnyMouseUp` / `capture_any_mouse_up` | `.capture_any_mouse_up(handler)` |
| `captureKeyDown` / `capture_key_down` | `.capture_key_down(handler)` |
| `captureKeyUp` / `capture_key_up` | `.capture_key_up(handler)` |
| `captureAction` / `capture_action` | `.capture_action(handler)` |

多参数 GPUI 方法在 RSX 中使用 tuple 语法：
`onMouseDown={(MouseButton::Left, handler)}`、`onDrag={(value, constructor)}`。

### 6. 嵌套元素

```rust
rsx! {
    <div>
        <h1>{"标题"}</h1>
        <p>{"描述"}</p>
        <div>
            <button>{"操作 1"}</button>
            <button>{"操作 2"}</button>
        </div>
    </div>
}
```

### 7. 表达式

```rust
rsx! {
    <div>
        {format!("Count: {}", self.count)}
        {self.render_child_component()}
        {if self.show {
            rsx! { <span>{"可见"}</span> }
        } else {
            rsx! { <span>{"隐藏"}</span> }
        }}
    </div>
}
```

### 8. 列表渲染

#### 使用迭代器（传统方式）

```rust
rsx! {
    <div>
        {self.items.iter().map(|item| {
            rsx! {
                <div key={item.id}>
                    {item.name.clone()}
                </div>
            }
        }).collect::<Vec<_>>()}
    </div>
}
```

#### 使用 for 循环语法糖

```rust
rsx! {
    <ul>
        {for item in &self.items {
            <li>{item.name.clone()}</li>
        }}
    </ul>
}
```

展开为：
```rust
div().children((&self.items).into_iter().map(|item| {
    div().child(item.name.clone())
}))
```

#### 循环安全 — `key` 属性

for 循环内有 stateful 属性（`onClick`、`onHover`、`onDrag`、`onAuxClick`、
`onA11yAction`、`active`、`activeClass`、`groupActive`、`tooltip`、`tooltipShowDelay`、
`focusable`、`role`、`ariaLabel`、`ariaDescription`、`accessibilityId`、`overflowScroll`、
`restrictScrollToAxis`、`trackScroll`、`externalDragPayload` 或 `overflow-scroll`）的元素**必须**提供
`id` 或 `key`，否则宏会报编译错误：

```rust
// ❌ 编译错误 — 所有 <li> 会共享相同的自动 ID
{for item in &self.items { <li onClick={handler}>{item}</li> }}

// ✅ key 使每次迭代获得唯一 ID
{for item in &self.items {
    <li key={item.id} onClick={handler}>{item.name.clone()}</li>
}}
// → div().id(("src/list.rs::__rsx_li_L42C8_", item.id as u64)).on_click(handler)…
```

`key` 由宏在编译期消费，**不会**生成 `.key()` 方法调用。
具体整数值（不超过 64 位）无需字符串分配，其他 `Display` 值保留借用格式化路径。
非 stateful 元素上的 `key` 会被静默忽略
（不会注入 `.id()`，不改变元素类型）。

for 循环也支持 range 和方法调用：

```rust
rsx! {
    <div>
        {for i in 0..5 {
            <span>{i}</span>
        }}
    </div>
}
```

### 9. 动态 Class

GPUI-RSX 同时支持静态和动态 `class` 属性。

#### 静态 Class（编译期——推荐）

```rust
// ✅ 最佳性能 - 编译时解析，支持文档列出的子集
rsx! {
    <div class="flex gap-4 bg-blue-500">
        {"静态样式"}
    </div>
}
```

#### 动态 Class（运行时）

```rust
let classes = if is_active { "flex gap-4" } else { "block" };
rsx! {
    <div class={classes}>
        {"动态样式"}
    </div>
}
```

> **运行时支持范围：** 常用布局/间距/文字排版工具类、完整 Tailwind 色板、
> 任意颜色（如 `bg-[#ff0000]`、`text-[#f00]`、`bg-[rgba(15,23,42,0.8)]`）、
> 任意间距和尺寸长度（如 `w-[280px]`、`h-[50%]`、`gap-[14px]`、`mx-[1.25rem]`）、
> 负值间距与尺寸（如 `-mt-2`、`-gap-4`、`-w-1/2`）、
> 分数尺寸（如 `w-6/24`），以及数值前缀回退（如 `gap-7`、`p-5`、`opacity-33.5`）。
> 真正不受支持的 class（如 Tailwind variants 或未知工具类）在 release 构建中**静默忽略**，
> 在 debug 构建中按调用点去重警告；`dynamic-class-report` 可在退出时汇总，
> 也可通过 `onUnknownClass` 显式处理。
>
> **推荐顺序**（按零运行时开销到完全动态排列）：
> 1. **字符串字面量**：`class="flex gap-4"` — 编译期展开
> 2. **组合数组或条件字面量**：`class={["flex", active && "bg-blue-500"]}` 或 `class={if active { "flex" } else { "hidden" }}` — 同样在编译期展开
> 3. **类型化属性**：`<div flex gap={px(self.gap)} />` — 编译期展开并做 Rust 类型检查
> 4. **`when` / `whenSome`**：`when={(cond, |el| el.flex())}` — 编译期展开，支持任意 GPUI 方法
> 5. **运行时动态字符串**：`class={expr}` — 使用基于 `StyleRefinement` 的运行时匹配器处理外部拼接字符串

**常见模式：**

```rust
// 条件结果赋给变量（运行时解析；宏不会追踪变量初始化表达式）
let btn_class = if primary { "bg-blue-500 text-white" } else { "bg-gray-200 text-black" };
rsx! { <div class={btn_class} /> }

// ✅ when 属性（编译期，完全灵活）
rsx! { <div when={(primary, |el| el.bg(rgb(0x3b82f6)).text_color(rgb(0xffffff)))} /> }

// ✅ 含数值前缀和任意颜色的动态字符串
let classes = format!("flex gap-{} bg-[#ff0000]", spacing);  // gap-7、gap-32 等均生效
```

### 10. 宏模式与展开预览

`rsx!` 默认是 permissive 模式：不能展开的静态 class 会在编译期警告。标识符形式会透传为 GPUI 方法，疑似拼写错误附带建议；非法 arbitrary value 会报编译错误。使用 `rsx_strict!` 可以拒绝不支持的静态 class：

```rust
use gpui_rsx::{rsx_expand, rsx_permissive, rsx_strict};

rsx_strict! { <div class="flex w-[280px]" /> }
rsx_permissive! { <div class="hover:bg-blue-500 flex" /> }

let preview = rsx_expand! {
    <div class="flex w-[280px] bg-[rgba(15,23,42,0.8)]" />
};
assert!(preview.contains("rgba"));
```

strict 模式下，动态 class 在运行时遇到不支持的 token 默认 panic；可用 `onUnknownClass={|class: &str| ...}` 提供自定义处理。`rsx_expand!` 返回字符串预览用于调试，不会对生成的 GPUI 表达式做类型检查。

动态 class 能力边界：

| 能力 | 静态 `class="..."` | 动态 `class={expr}` |
|------|--------------------|---------------------|
| 布局、间距、尺寸 | 支持 | 支持子集 |
| 颜色和透明度 | 支持 | 支持 |
| 任意长度/颜色 | 支持 | 支持 |
| 分数尺寸 | 支持 | 支持 |
| 负值间距/尺寸 | 支持 | 支持（数值形式） |
| stateful scroll class | 支持并自动注入 ID | 不支持 |
| 状态前缀（`hover:`、`focus:`、`active:`、group） | 支持 | 不支持 |
| 响应式 / `dark:` 前缀 | permissive 警告，strict 报错 | permissive 在 debug 提示；strict panic 或自定义回调 |

### 11. 桌面三栏布局

```rust
rsx! {
    <div class="flex h-full w-full bg-zinc-100">
        <nav class="w-[72px] min-w-[72px] bg-zinc-950" />

        <aside class="w-[280px] min-w-[280px] border-r border-zinc-200 bg-white">
            {"项目与任务"}
        </aside>

        <main class="flex-1 min-w-0 p-[18px]">
            {"对话、计划、diff 和完成页"}
        </main>

        <aside class="w-6/24 min-w-[320px] max-w-[460px] border-l border-zinc-200 bg-white">
            {"执行轨迹"}
        </aside>
    </div>
}
```

`min-w-0` 对桌面分栏布局很重要，它允许中间区域收缩，而不是把固定侧栏挤出窗口。

### 12. 展开语法

```rust
rsx! {
    <div>
        {...items.iter().map(|item| rsx! { <span>{item}</span> })}
    </div>
}
```

### 13. 属性映射参考

大多数 camelCase 属性会映射为 GPUI 的 snake_case 方法；特殊标志行为见下表：

| RSX 属性 | 生成的 GPUI 代码 |
|----------|------------------|
| `opacity` | `.opacity()` |
| `visible` / `invisible` | `.visible()` / `.invisible()` |
| `width` / `height` | `.w()` / `.h()` |
| `minWidth` / `maxWidth` | `.min_w()` / `.max_w()` |
| `minHeight` / `maxHeight` | `.min_h()` / `.max_h()` |
| `gapX` / `gapY` | `.gap_x()` / `.gap_y()` |
| `flexBasis` | `.flex_basis()` |
| `flexGrow` / `flexShrink`（标志） | `.flex_grow_1()` / `.flex_shrink_1()` |
| `fontSize` | `.text_size()` |
| `lineHeight` | `.line_height()` |
| `fontWeight` | `.font_weight()` |
| `fontFamily` | `.font_family()` |
| `textAlign` | `.text_align()` |
| `textColor` | `.text_color()` |
| `backgroundColor` | `.bg()` |
| `borderColor` | `.border_color()` |
| `borderTop` / `borderBottom` | `.border_t(value)` / `.border_b(value)` |
| `borderLeft` / `borderRight` | `.border_l(value)` / `.border_r(value)` |
| `border_t` / `border_b` / `border_l` / `border_r`（标志） | `.border_t_1()` / `.border_b_1()` / `.border_l_1()` / `.border_r_1()` |
| `roundedTop` / `roundedBottom` | `.rounded_t()` / `.rounded_b()` |
| `roundedTopLeft` / `roundedTopRight` | `.rounded_tl()` / `.rounded_tr()` |
| `roundedBottomLeft` / `roundedBottomRight` | `.rounded_bl()` / `.rounded_br()` |
| `boxShadow` | `.shadow()` |
| `inset` | `.inset()` |

不在此表中的属性将原样透传（如 `bg={color}` → `.bg(color)`）。

> **关于 z 轴：** 最新 GPUI 没有 `z-index` 字段，也没有 `.z_index()` builder。
> 同一父节点下的叠放顺序由 child 的绘制顺序决定，后面的 sibling 会盖在前面的 sibling 上；
> 浮层通常用 `absolute`/`relative` 结构或 GPUI 的 overlay / popover / modal 等机制实现。
> 因此 `z-*` class 和 `zIndex` 属性不会被映射。

### 14. 使用 `when` 和 `whenSome` 进行条件样式

#### when - 根据条件应用样式

```rust
rsx! {
    <div
        flex
        when={(is_active, |this| {
            this.bg(rgb(0x3b82f6))
                .text_color(rgb(0xffffff))
        })}
    >
        {"按钮"}
    </div>
}
```

#### whenSome - 当 Option 有值时应用样式

```rust
let custom_width: Option<f32> = Some(200.0);

rsx! {
    <div
        flex
        whenSome={(custom_width, |this, w| this.w(px(w)))}
    >
        {"内容"}
    </div>
}
```

#### whenClass - 根据条件应用静态 class

```rust
rsx! {
    <div
        class="flex px-2"
        whenClass={(active, "bg-neutral-900 text-white")}
        whenClass={(!active, "text-neutral-600")}
    />
}
```

`whenClass` 只接受字符串字面量。`overflow-scroll` 这类需要 stateful ID 的 class 会被拒绝；需要 ID 敏感的 GPUI 方法时，请使用 `when={(cond, |el| el.overflow_scroll())}`。

#### 状态 class 属性 - hover/focus/active

状态样式可以用静态 class 表达时，使用 `hoverClass`、`focusClass` 和 `activeClass`：

```rust
rsx! {
    <button
        class="px-4 py-2 rounded-md bg-blue-500 text-white"
        hoverClass="bg-blue-600"
        focusClass="border-blue-500"
        activeClass="opacity-75"
    />
}
```

这些属性会编译为 GPUI `StyleRefinement` 闭包。它们只接受字符串字面量；`overflow-scroll` 或 `debug-outline` 这类需要元素级 stateful 方法的 class 会被拒绝。`activeClass` 会触发自动 ID 注入；`hoverClass` 和 `focusClass` 不会。

`groupHover` 走 GPUI 的非 stateful 样式闭包路径。`groupActive` 需要 stateful ID。
`groupDragOver` 不作为属性暴露，因为 GPUI 需要显式拖拽数据类型；请使用 `when` 或 `base`
并直接调用 `group_drag_over::<YourType>(...)`。

#### 多个条件

```rust
rsx! {
    <button
        class="px-4 py-2 rounded-md"
        when={(is_selected, |this| this.bg(rgb(0x3b82f6)))}
        when={(is_disabled, |this| this.bg(rgb(0xe5e7eb)))}
        whenSome={(custom_color, |this, color| this.bg(rgb(color)))}
    >
        {"按钮"}
    </button>
}
```

### 15. styled 标志（默认标签样式）

`styled` 标志会根据标签名注入合理的默认样式：

```rust
rsx! {
    <h1 styled>{"标题"}</h1>
    // 展开为: div().text_3xl().font_weight(FontWeight::BOLD).child("标题")

    <button styled>{"点击"}</button>
    // 展开为: div().cursor_pointer().child("点击")
}
```

各标签默认样式：

| 标签 | 默认样式 |
|------|---------|
| `h1` | `text-3xl font-bold` |
| `h2` | `text-2xl font-bold` |
| `h3` | `text-xl font-bold` |
| `h4` | `text-lg font-bold` |
| `h5` | `text-base font-bold` |
| `h6` | `text-sm font-bold` |
| `button`, `a` | `cursor-pointer` |
| `input`, `textarea` | `px-2 py-1` |
| `ul`, `ol` | `flex flex-col` |
| `li` | `flex items-center` |
| `p` | `text-base` |
| `label` | `text-sm` |
| `form` | `flex flex-col gap-4` |

用户属性在默认样式之后应用，可以覆盖。

## 🎯 完整示例

### 任务清单视图

```rust
use gpui::component::button::{Button, ButtonVariants as _};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::{rsx, rsx_listener};

struct Task {
    id: u64,
    title: SharedString,
    done: bool,
}

struct TaskBoard {
    tasks: Vec<Task>,
    next_id: u64,
}

impl Render for TaskBoard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        rsx! {
            <div class="flex flex-col gap-12 p-20">
                <header class="flex items-center justify-between">
                    <h1 class="text-2xl font-bold">{"任务清单"}</h1>
                    <Button("add-task")
                        label="新增任务"
                        primary
                        onClick={rsx_listener!(cx, notify, |view, _, _, _| {
                            let id = view.next_id;
                            view.next_id += 1;
                            view.tasks.push(Task {
                                id,
                                title: format!("任务 #{id}").into(),
                                done: false,
                            });
                        })}
                    />
                </header>

                <div class="flex flex-col gap-8">
                    {for task in &self.tasks {
                        <div
                            key={task.id}
                            class={[
                                "flex items-center justify-between p-10 rounded-md cursor-pointer",
                                if task.done { "bg-gray-100 text-gray-500" } else { "bg-white text-gray-900" },
                            ]}
                            onClick={
                                let id = task.id;
                                rsx_listener!(cx, notify, move |view, _, _, _| {
                                    if let Some(item) = view.tasks.iter_mut().find(|t| t.id == id) {
                                        item.done = !item.done;
                                    }
                                })
                            }
                        >
                            <span>{task.title.clone()}</span>
                            <span class="text-xs">{if task.done { "已完成" } else { "进行中" }}</span>
                        </div>
                    }}
                </div>
            </div>
        }
    }
}
```

## 🔧 高级用法

### 自定义组件

`#[component]` 支持具名字段结构体和同步函数，生成必填 prop 的编译期检查、默认值及 children builder：

```rust
#[gpui_rsx::component]
fn Badge(label: SharedString, #[prop(default)] highlighted: bool) -> impl IntoElement {
    rsx! { <div class="rounded-md p-2" whenClass={(highlighted, "bg-blue-500")}>{label}</div> }
}

let badge = rsx! { <Badge label="Inbox" highlighted /> };
```

结构体组件配合 `#[derive(IntoElement)]` 与 `RenderOnce`，使用相同的 prop 规则（包含 `#[slot]` 具名插槽与 `#[style]` 样式透传）。
`#[deprecated(note = "use NewBadge")]` 会在组件使用处提示迁移。
完整示例见[定义组件](https://wsafight.github.io/gpui-rsx/zh-cn/usage/define-components/)和[具名插槽](https://wsafight.github.io/gpui-rsx/zh-cn/usage/slots/)。

### Builder 构造组件

通过 `Type::new(...)` 构造的组件（或小写工厂函数）可以直接用 `<Tag(...)>` 传参；复用预先配置的 builder 时使用 `base={expr}`：

```rust
rsx! {
    <Button("continue")
        label={"继续"}
        small
        primary
    />
}
```

这会展开为 `Button::new("continue").label("继续").small().primary()`。使用 `base={Button::new("continue")}` 时，`base` 属性由宏消费，不会生成 `.base(...)`。

支持路径型组件 tag，适合组件放在模块里的场景：

```rust
rsx! {
    <ui::TaskCard(task.id)
        title={task.title.clone()}
    />
}
```

混用 `gpui-component` 时，保持 import 显式，并用 `<Button(...)>` 或 `base={...}` 表达需要 ID 或自定义参数的构造函数：

```rust
use gpui::component::button::{Button, ButtonVariants as _};
use gpui::component::Sizable as _;

rsx! {
    <Button("continue")
        label={"继续"}
        small
        primary
    />
}
```

### 条件渲染

```rust
rsx! {
    <div>
        {if self.loading {
            rsx! { <div>{"Loading..."}</div> }
        } else if let Some(error) = &self.error {
            rsx! { <div class="text-red-500">{error.clone()}</div> }
        } else {
            rsx! { <div>{self.render_content()}</div> }
        }}
    </div>
}
```

### 动态样式

```rust
fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let bg_color = if self.is_active {
        rgb(0x3b82f6)
    } else {
        rgb(0x6b7280)
    };

    rsx! {
        <div bg={bg_color} class="px-4 py-2 rounded-md">
            {"Button"}
        </div>
    }
}
```

## 📊 性能

静态 class、字面量 `if` / `match` 分支及 `whenClass` 在编译期生成普通 GPUI builder 调用。
动态字符串在运行时解析；整数动态 key 使用 GPUI 的命名整数 ID，字符串及自定义 `Display`
key 保留格式化回退。

调用点较多时，在 crate 根添加 `gpui_rsx::rsx_runtime!();`，并配置：

```toml
[options]
dynamic-runtime = "rsx_runtime"
```

本机 50 个动态调用点的 stub 测试中，release 编译从 12.84s 降至 0.89s。
该数据预热了依赖、关闭增量，仅反映生成代码的编译成本。
设置说明和测量条件见[性能指南](https://wsafight.github.io/gpui-rsx/zh-cn/guides/performance/)。

## 🛠️ 开发

### 构建

```bash
cd gpui-rsx
cargo build
```

### 测试

```bash
cargo test --test macro_tests
```

### 展开宏（调试）

```bash
# 安装 cargo-expand
cargo install cargo-expand

# 查看展开后的代码
cargo expand --lib
```

## 💡 最佳实践

### 1. 组件拆分

将复杂的 UI 拆分为小的、可复用的组件：

```rust
// ✅ 推荐：拆分为多个方法
fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    rsx! {
        <div>
            {self.render_header()}
            {self.render_content()}
            {self.render_footer()}
        </div>
    }
}

fn render_header(&self) -> impl IntoElement {
    rsx! { <header>{"Header"}</header> }
}
```

### 2. 使用常量

将重复的样式提取为常量：

```rust
const PRIMARY_BG: Rgb = rgb(0x3b82f6);
const PRIMARY_TEXT: Rgb = rgb(0xffffff);

rsx! {
    <button bg={PRIMARY_BG} text_color={PRIMARY_TEXT}>
        {"Button"}
    </button>
}
```

### 3. 避免过度嵌套

```rust
// ❌ 不推荐：过度嵌套
rsx! {
    <div>
        <div>
            <div>
                <div>
                    {"Content"}
                </div>
            </div>
        </div>
    </div>
}

// ✅ 推荐：扁平化结构
rsx! {
    <div class="flex flex-col gap-4">
        {"Content"}
    </div>
}
```

## 🐛 常见问题

### Q1: 如何在 RSX 中使用变量？

```rust
let title = "Hello";
rsx! {
    <div>{title}</div>
}
```

### Q2: 如何处理 Option 类型？

```rust
rsx! {
    <div>
        {if let Some(text) = &self.optional_text {
            rsx! { <span>{text.clone()}</span> }
        } else {
            rsx! { <span>{"No text"}</span> }
        }}
    </div>
}
```

### Q3: 宏展开后的代码是什么样的？

使用 `rsx_expand!` 查看局部字符串预览，或用 `cargo expand` 查看完整 crate 展开：

```rust
let preview = gpui_rsx::rsx_expand! {
    <div class="flex w-[280px] bg-[rgba(15,23,42,0.8)]" />
};
```

```bash
cargo expand --lib
```

### Q4: 支持哪些元素？

`div`、`span`、`button` 和 `input` 等标签默认创建 GPUI 容器。需要按钮或文本输入行为时，请使用[原生组件](https://wsafight.github.io/gpui-rsx/zh-cn/guides/gpui-component/)。

### Q5: 可以使用动态 class 值吗？

可以，但有重要限制：

```rust
// ✅ 静态字面量（编译期，支持文档列出的子集——推荐）
rsx! { <div class="flex gap-4" /> }

// ✅ 独立属性（编译期，类型检查）
rsx! { <div bg={dynamic_color} flex /> }

// ✅ when 条件样式（编译期，完全灵活）
rsx! { <div when={(is_active, |this| this.bg(rgb(0x3b82f6)))} /> }

// ✅ 含数值、任意长度和任意颜色的动态表达式
let classes = if active { "flex gap-4" } else { "block" };
rsx! { <div class={classes} /> }
// 动态前缀和未知工具类在 debug 构建中提示。
// 状态前缀请使用静态字面量，或用 onUnknownClass 自定义处理。
```

**建议：** 需要动态样式时，优先使用 `when`/`whenSome` 或独立值属性（如 `bg={color}`）——它们是编译期处理，支持所有 GPUI 提供的功能。

### Q6: 如何在 Fragment 中混合不同元素类型？

`rsx!` 的 Fragment 返回 `Vec<impl IntoElement>`，因此多个根节点需要是同一个具体类型。多数场景更推荐用父元素包起来：

```rust
rsx! {
    <div>
        <div />
        {Button::new("save")}
    </div>
}
```

需要混合不同根元素类型时，使用 `rsx_fragment!` 统一返回 `Vec<gpui::AnyElement>`：

```rust
gpui_rsx::rsx_fragment! {
    <>
        <div />
        {Button::new("save")}
    </>
}
```

## 🤝 贡献

欢迎贡献！请随时提交 Issue 或 Pull Request。

### 开发流程

1. Fork 项目
2. 创建功能分支: `git checkout -b feature/amazing-feature`
3. 提交更改: `git commit -m 'Add amazing feature'`
4. 推送分支: `git push origin feature/amazing-feature`
5. 提交 Pull Request

### 代码规范

- 使用 `rustfmt` 格式化代码
- 使用 `clippy` 检查代码质量
- 为新功能添加测试
- 更新文档

## 📝 许可

MIT License

## 🙏 致谢

灵感来源于：
- [Dioxus RSX](https://dioxuslabs.com/) - RSX 语法设计
- [Yew html! macro](https://yew.rs/) - html! 宏
- [React JSX](https://react.dev/) - JSX 语法
- [GPUI](https://www.gpui.rs/) - 底层 UI 框架

---

**让 GPUI 开发更加愉快！** 🎉

## 开发工具

安装 `cargo-rsx` 0.15.0（Rust 1.98+）即可使用 `dev`、`doctor`、`lint`、`fmt`、`migrate`、
`convert`、`preview --watch` 和 `lsp`。参见[工具指南](https://wsafight.github.io/gpui-rsx/zh-cn/guides/tooling/)
与 [WASM Playground](https://wsafight.github.io/gpui-rsx/zh-cn/playground/)。
编辑器适配位于 `editors/`，发布附件包含可安装的 VSIX，市场上架状态另行记录。
