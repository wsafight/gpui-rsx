---
title: 依赖冲突
description: 检查依赖树中是否出现了多个 GPUI 版本，并确认 Rust 工具链。
---

检查依赖树中是否出现了多个 GPUI 版本，并确认 Rust 工具链。

## 出现重复 GPUI Crate

如果 `gpui-component` 类型和应用类型不匹配，先检查依赖树：

```bash
cargo tree --manifest-path demo/Cargo.toml --locked -i gpui
```

采用[兼容性说明](/gpui-rsx/zh-cn/compatibility/)中的单一 Kit 依赖，通过 `gpui::component` 导入组件。仓库内可用 `cargo xtask check-gpui` 检查配套快照和共享的 GPUI 类型。

## 更新依赖后 Demo 检查失败

运行：

```bash
cargo check --manifest-path demo/Cargo.toml --bins --locked
```

如果 `--locked` 因 lockfile 需要变化而失败，需要明确判断是否真的要移动 GPUI 目标快照版本。不要在应用兼容性检查中随意更新 lockfile。

## `gpui-pre-macros` 报 `E0658` `trim_prefix_suffix`

```text
error[E0658]: use of unstable library feature `trim_prefix_suffix`
```

Kit 1.1.0 仍重导出 `gpui-pre-macros`。请使用 demo 固定的 Rust 1.100.1；如果两个通配符导入使派生宏冲突，写作 `#[derive(gpui::IntoElement)]`。
