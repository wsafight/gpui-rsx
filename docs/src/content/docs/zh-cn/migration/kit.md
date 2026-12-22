---
title: 切换到 GPUI Kit
description: 通过同一个 GPUI 依赖引入引擎、控件和平台支持。
---

通过同一个 GPUI 依赖引入引擎、控件和平台支持。

## Zed Git 迁移到 GPUI Kit

用 Kit 替换单独的 Zed Git `gpui`、`gpui_platform` 和 Git `gpui-component`
依赖；保留 `gpui` crate 名称，供生成代码使用：

```toml
[dependencies]
gpui = { package = "gpui-kit", version = "=1.1.0" }
gpui-rsx = "0.17.0"
```

Kit 1.1.0 固定 `gpui = 0.3.0`。从 `gpui::component` 导入带样式控件，
从 `gpui::base` 导入基础行为。将 `gpui_platform::application()` 改为
`gpui::application()`；打开窗口前初始化 Kit，并挂载其根视图：

```rust
gpui::application().with_assets(gpui::assets::Assets).run(|cx| {
    gpui::init(cx);
    gpui::open_window(gpui::WindowOptions::default(), cx, |_, cx| {
        cx.new(|_| MyView)
    }).detach_and_log_err(cx);
});
```

依赖变更后重新生成并提交应用的 lockfile。仓库 demo 使用 Rust 1.100.1；宏与 core
的 MSRV 仍为 Rust 1.88。合入前检查 `cargo xtask check-gpui` 和真实 demo bins。
GPUI Fast 是单独的可选后端，不在当前兼容性目标中。

`gpui-component` 主题预设现在生成 `cx.theme().colors.<field>`，避免 `list`
颜色与 `Theme.list` 配置字段重名。使用预设时导入 `gpui::component::ActiveTheme`。

[核对当前依赖版本](/gpui-rsx/zh-cn/compatibility/)
