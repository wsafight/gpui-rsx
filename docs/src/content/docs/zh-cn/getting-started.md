---
title: 快速开始
description: 安装 GPUI-RSX，配置 GPUI Kit，并运行你的第一个原生 GPUI 桌面视图。
---

本页用一个原生计数器窗口演示如何更新状态和重绘界面。想先试写 RSX，可以打开[在线体验](/gpui-rsx/zh-cn/playground/)，无需安装 Rust。

[Kit 示例](/gpui-rsx/zh-cn/compatibility/)使用 Rust 1.100.1，还需要当前系统的原生图形编译环境。Rust 1.88 只适用于宏和核心库，可选的 CLI 需要 Rust 1.98。

## 1. 添加依赖

新建项目并进入项目目录。已有项目可以跳过这一步。

```sh
cargo new rsx-counter
cd rsx-counter
```

在 `Cargo.toml` 已有的 `[dependencies]` 下添加两行：

```toml title="Cargo.toml"
gpui = { package = "gpui-kit", version = "=1.1.0" }
gpui-rsx = "0.17.0"
```

宏展开后通过 `gpui` 这个别名访问 Kit 提供的引擎、控件和图标，不需要再引入另一份 GPUI 引擎。构建后将 `Cargo.lock` 提交到仓库。

> 如果你正在从 Zed Git 依赖或官方 `gpui = "0.2.2"` 迁移，请参阅[迁移指南](/gpui-rsx/zh-cn/guides/migration/)。

## 2. 编写第一个视图

将 `src/main.rs` 替换为下面的完整计数器示例。请务必同时导入 `gpui::*` 和 `gpui::prelude::*`，让宏展开后的 builder 方法位于当前作用域中：

```rust title="src/main.rs"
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        rsx! {
            <div
                class="size-full flex flex-col gap-[16px] p-[24px]"
                bg={cx.theme().background}
                text_color={cx.theme().foreground}
            >
                <h1 class="text-xl font-bold">{format!("Count: {}", self.count)}</h1>
                <p class="text-sm text-gray-500">
                    {"静态 RSX 会在编译期直接展开为原生 GPUI builder 调用。"}
                </p>
                <Button("increment")
                    label="加一"
                    primary
                    onClick={rsx_listener!(cx, notify, |view, _, _, _| {
                        view.count += 1;
                    })}
                />
            </div>
        }
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx: &mut App| {
        gpui::init(cx);
        gpui::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|_| CounterView::default())
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
```

## 3. 运行应用

在应用根目录执行：

```sh
cargo run
```

窗口最初显示 `Count: 0`。点击一次**加一**，数字应变为 `Count: 1`。示例中的 `notify` 会在回调修改 `view.count` 后通知视图重绘。

:::tip[直接运行仓库里的示例]
下面的命令需要在 **GPUI-RSX 仓库根目录**执行，不适用于刚创建的 `rsx-counter`。完整列表见[可运行示例](/gpui-rsx/zh-cn/examples/demos/)。

```sh
cargo +1.100.1 run --manifest-path demo/Cargo.toml --bin starter --locked
cargo +1.100.1 run --manifest-path demo/Cargo.toml --bin incident_console --locked
```
:::

## 下一步阅读

- [读懂计数器示例](/gpui-rsx/zh-cn/examples/counter/)，学习标签、属性和带 key 的列表。
- [语法参考](/gpui-rsx/zh-cn/usage/syntax/)：按标签、子节点或组件查找写法。
- **[Class 处理](/gpui-rsx/zh-cn/usage/class/)** — 深入了解静态展开、条件数组、状态变体与动态匹配边界。
- **[主题与设计令牌](/gpui-rsx/zh-cn/guides/theming/)** — 用 `rsx.toml` 统一管理颜色、间距与字体令牌。
- **[ID 与 Key](/gpui-rsx/zh-cn/usage/ids/)** — 理解自动 ID 生成机制及循环中 `key` / `id` 的选择。
- **[CLI 与编辑器](/gpui-rsx/zh-cn/guides/tooling/)** — 配置 VS Code / Zed LSP、格式化、Lint 与 `cargo rsx dev`。
- **[事故响应控制台](/gpui-rsx/zh-cn/examples/incident-console/)** — 学习完整的多栏原生桌面应用架构。
