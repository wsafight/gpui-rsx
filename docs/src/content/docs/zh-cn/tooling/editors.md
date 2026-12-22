---
title: VS Code 与 Zed
description: 先安装 `cargo-rsx`，确保编辑器可以找到 `cargo rsx lsp`。
---

先安装 `cargo-rsx`，确保编辑器可以找到 `cargo rsx lsp`。

## 安装扩展

| 编辑器 | 配置方式 |
| --- | --- |
| **VS Code** | 从 [0.18.0 Release](https://github.com/wsafight/gpui-rsx/releases/tag/v0.18.0) 下载 `.vsix`，执行 **Extensions: Install from VSIX** 安装。 |
| **Zed** | 将本仓库的 `editors/zed` 安装为开发扩展；如自定义了 Rust 语言服务器，请将 `"gpui-rsx"` 与 `"rust-analyzer"` 并列配置。 |

两款扩展均通过 `cargo rsx lsp` 与 `rust-analyzer` 协同工作，提供：
- 静态 class、标签名、GPUI 方法及跨文件 `#[component]` 属性补全。
- 悬停查看展开代码与静态 Inspector 摘要、组件/属性文档、增量语义高亮（`semanticTokens/full/delta`）与 `rsx.toml` 颜色色块预览。
- 跨文件组件与 `rsx.toml` 主题令牌跳转定义（`textDocument/definition`），以及组件、属性和主题令牌的引用查找（`textDocument/references`）与安全重命名（`textDocument/rename`）。
- 诊断与快速修复（裸文本、闭合标签不匹配、缺失必填 prop、循环缺失 key、未导入组件自动导入）。
- 自动监听 `rsx.toml` 与 `Cargo.toml` 变更并重新分析。

:::tip[在编辑器中开启 RSX 格式化]
为避免覆盖 `rustfmt` 对普通 Rust 代码的格式化，编辑器内 RSX 格式化默认关闭，可按需开启：
- **VS Code：** 设置 `"gpuiRsx.format.enable": true`（若找不到可执行文件，可配置 `gpuiRsx.serverPath`）。
- **Zed：** 设置 `{"lsp": {"gpui-rsx": {"initialization_options": {"formatting": true}}}}`。
:::
