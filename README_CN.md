# GPUI-RSX

[English](./README.md) | 简体中文

[![CI](https://github.com/wsafight/gpui-rsx/actions/workflows/ci.yml/badge.svg)](https://github.com/wsafight/gpui-rsx/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/wsafight/gpui-rsx/branch/main/graph/badge.svg)](https://codecov.io/gh/wsafight/gpui-rsx)
[![Crates.io](https://img.shields.io/crates/v/gpui-rsx.svg)](https://crates.io/crates/gpui-rsx)
[![Documentation](https://docs.rs/gpui-rsx/badge.svg)](https://docs.rs/gpui-rsx)

用 RSX 标签和 Rust 表达式编写原生 GPUI 桌面界面。宏在编译时生成 GPUI 方法调用，可以和现有的 Rust 组件混用。

[快速开始](https://wsafight.github.io/gpui-rsx/zh-cn/getting-started/) · [在线体验](https://wsafight.github.io/gpui-rsx/zh-cn/playground/) · [中文文档](https://wsafight.github.io/gpui-rsx/zh-cn/) · [API 参考](https://wsafight.github.io/gpui-rsx/zh-cn/reference/api/)

```rust
rsx! {
    <div class="flex flex-col gap-8 p-16">
        <h1 class="text-xl font-bold">{project.name.clone()}</h1>
        <p>{format!("{} tasks", project.tasks.len())}</p>
    </div>
}
```

[事故响应控制台](https://wsafight.github.io/gpui-rsx/zh-cn/examples/incident-console/)使用虚拟列表展示 10 万条模拟记录。另有[任务列表、项目看板和原生控件示例](https://wsafight.github.io/gpui-rsx/zh-cn/#native-apps)。

<a href="https://wsafight.github.io/gpui-rsx/zh-cn/examples/incident-console/"><img src="./docs/public/incident-console.webp" width="640" alt="事故响应控制台的筛选器、队列和服务指标"></a>

## 运行示例

安装[平台依赖](./demo/README.md)后，在仓库根目录运行计数器。点击 `Increment`，窗口里的计数就会加一。

```sh
cargo +1.100.1 run --manifest-path demo/Cargo.toml --bin starter --locked
```

## 接入项目

将下面的依赖加入 `Cargo.toml`。已有 GPUI 项目可以[先迁移一个视图](https://wsafight.github.io/gpui-rsx/zh-cn/migration/incremental/)。

<!-- gpui-rsx:compat:start -->
### 已验证的兼容版本

| GPUI-RSX | GPUI Kit | GPUI snapshot | Component |
| --- | --- | --- | --- |
| `0.15.0` | `1.1.0` | `gpui@0.3.0` | `gpui-component@1.1.0` |

此矩阵来自 demo/Cargo.lock。Kit 统一提供 GPUI、组件和资源；以下 Cargo 别名保留 RSX 展开所需的 gpui:: 路径。请提交应用的 lockfile。

```toml
[dependencies]
gpui = { package = "gpui-kit", version = "=1.1.0" }
gpui-rsx = "0.15.0"
```
<!-- gpui-rsx:compat:end -->

<details>
<summary>展开完整计数器代码（src/main.rs）</summary>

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

</details>

## 写 RSX 时要注意什么？

- **控件**：`<button>` 是容器。需要按钮行为时，使用 [`<Button("save")>` 等原生组件](https://wsafight.github.io/gpui-rsx/zh-cn/usage/components/)。
- **间距**：`gap-4` 默认是 4px，`rsx_tw!` 中则是 16px。[间距刻度](https://wsafight.github.io/gpui-rsx/zh-cn/usage/utilities/)
- **样式**：静态 `class` 在编译时展开，动态拼接的字符串需要在运行时解析。[条件样式与动态 class](https://wsafight.github.io/gpui-rsx/zh-cn/usage/class/)
- **编辑器**：安装 [`cargo-rsx`](https://wsafight.github.io/gpui-rsx/zh-cn/guides/tooling/) 后，可在 [VS Code 和 Zed](https://wsafight.github.io/gpui-rsx/zh-cn/tooling/editors/) 中使用补全、诊断和快速修复。

---

[更新日志](./CHANGELOG_CN.md) · [架构](./ARCHITECTURE_CN.md) · [参与贡献](./CONTRIBUTING.md) · [MIT 许可证](./LICENSE)
