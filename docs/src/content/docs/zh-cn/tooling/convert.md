---
title: JSX 转换与预览
description: 先转换组件并预览静态布局。迁移间距前请先核对改动，再写入磁盘。
---

[安装 CLI](/gpui-rsx/zh-cn/guides/tooling/) 后，按需要分别执行以下命令。转换 JSX 不会改动现有的 Rust 文件。

## 转换组件

```sh
cargo rsx convert component.tsx --tailwind
```

转换器用 SWC 解析源码，保留简单标识符与成员访问。请逐条核对 JS 表达式、事件回调和不支持的 class 的转换提示。传入 `--tailwind` 会生成 `rsx_tw! { ... }`。

## 预览 Rust 文件

```sh
cargo rsx preview src/main.rs --watch
```

打开 `http://127.0.0.1:9230`。修改 `.rs` 或 `rsx.toml` 时预览会自动刷新。与[在线体验](/gpui-rsx/zh-cn/playground/)一样，这里只模拟静态布局，不执行 Rust 表达式或检查类型。交互效果请在原生 GPUI 中验证。

## 一次性迁移间距

[切换间距刻度](/gpui-rsx/zh-cn/migration/spacing/)前，先预览改动：

```sh
cargo rsx migrate src/main.rs
```

确认差异后，执行 `cargo rsx migrate src/main.rs --write`。**只运行一次**，每次都会把数值间距除以 4。`rsx_tw!`、带单位的长度和分数不受影响。完成后再启用 `tailwind-scale` 或设置 `[options] spacing-scale = "tailwind"`。
