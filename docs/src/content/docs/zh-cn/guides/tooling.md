---
title: CLI 与编辑器
description: 安装 cargo-rsx，执行诊断、格式化、JSX 转换、展开预览，并配置 VS Code 与 Zed 语言服务。
---

`cargo-rsx` CLI 与编辑器语言服务（`cargo rsx lsp`）和过程宏共用同一套 Rust 解析器、class 目录与 `rsx.toml` 配置。安装 CLI 需要 Rust 1.98+（`gpui-rsx` 宏与核心库本身支持 Rust 1.88+）。

## 常用命令速查

| 命令 | 用途 |
| --- | --- |
| `cargo rsx doctor` | 检查 GPUI 依赖图、别名一致性与热更新就绪状态 |
| `cargo rsx dev` | 执行热更新预检并启动 `dx serve --hot-patch` |
| `cargo rsx lint` | 扫描工作区内的 RSX 宏（支持 `--deny-warnings`、`--fix`、`--dry-run`、`--a11y`、`--json`） |
| `cargo rsx fmt` | 仅格式化 RSX 宏体，不改动周围 Rust 代码（`--check`、`--write`、`--diff`） |
| `cargo rsx inspect` | 解释元素对应的 GPUI 调用、静态样式覆盖顺序、自动 ID 触发原因与 class 路径 |
| `cargo rsx perf` | 统计动态 class 调用点与嵌套循环，并支持 `--check` / `--baseline` CI 预算回归检查 |
| `cargo rsx refactor` | 查找组件引用，并安全重命名组件、属性或主题 Token（默认 diff 预览，`--write` 写回） |
| `cargo rsx stories` | 启动原生 GPUI 组件工作台（支持 `--check`、`--theme`、`--state`、`--width`） |
| `cargo rsx visual` | 对比组件截图基线并生成 PNG 差异图（`compare`、`approve`） |
| `cargo rsx theme` | 校验、列出、解释、审计 `rsx.toml` 令牌并查找引用或未使用项 |
| `cargo rsx expand` | 打印独立 RSX 宏体的完整 Rust 展开代码 |
| `cargo rsx convert` | 将 JSX / TSX 转换为 RSX，并附带人工审阅提示 |
| `cargo rsx preview` | 在 `http://127.0.0.1:9230` 启动本地静态布局实时预览 |
| `cargo rsx migrate` | 迁移至 Tailwind 4px 刻度时将数值类批量除以 4（`--check`、`--write`、`--diff`） |
| `cargo rsx lsp` | 驱动 VS Code 与 Zed 扩展的语言服务器 |

## 1. 安装与环境诊断

在应用的 `Cargo.toml` 所在目录执行：

```sh
cargo install cargo-rsx --version 0.17.0 --locked
cargo rsx doctor --manifest-path Cargo.toml
```

`doctor` 检查 Cargo 解析出的依赖图，包括别名、Git 依赖和已发布的包。使用[已验证的 Kit 配置](/gpui-rsx/zh-cn/compatibility/)时，应只看到一个 `gpui 0.3.0` 引擎。

要检查仓库里的热更新样例，请在 **GPUI-RSX 仓库根目录**执行：

```sh
cargo rsx dev --check --manifest-path tests/fixtures/hot-reload/Cargo.toml --features hotreload,kit
```

在自己的项目里运行 `cargo rsx dev my-bin`，把 `my-bin` 换成应用的二进制名称。

`cargo rsx dev` 在省略 `--features` 时会自动检测包的 `hotreload` / `hot-reload` feature，检查 `dx serve --hot-patch` 支持（可通过环境变量 `RSX_DX` 指定二进制路径），并提示可能被 Dioxus CLI 拦截的 `rsx` 宏。详见[热更新排查](/gpui-rsx/zh-cn/troubleshooting/hot-reload/#dx-serve---hot-patch-没有响应-rsx-修改)。

## 按任务查命令

- [检查、格式化和查看宏展开](/gpui-rsx/zh-cn/tooling/checks/)
- [转换 JSX、预览界面与迁移间距](/gpui-rsx/zh-cn/tooling/convert/)
- [连接 VS Code 或 Zed](/gpui-rsx/zh-cn/tooling/editors/)

如需了解本地原生开发重载循环，请参阅[测量开发重载](/gpui-rsx/zh-cn/performance/reload/#测量开发重载)。
