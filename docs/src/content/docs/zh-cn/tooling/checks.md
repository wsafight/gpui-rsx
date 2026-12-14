---
title: 检查、格式化与展开
description: 在 CI 中先检查宏，不写入文件。确认需要修改源码时再用 `fmt --write`。
---

在 CI 中先检查宏，不写入文件。确认需要修改源码时再用 `fmt --write`。

## Lint 检查与格式化

```sh
cargo rsx lint --deny-warnings
cargo rsx lint --min-severity warning --json
cargo rsx fmt --check
cargo rsx fmt src/main.rs --write
```

- **工作区感知：** `lint` 自动遍历 workspace 成员并读取各自包的 `rsx.toml` 与 `tailwind-scale` feature（可用 `--tailwind` 强制覆盖）。`--quiet` / `-q` 仅显示错误，但 `--deny-warnings` 仍会对被过滤的警告返回失败状态。
- **无侵入格式化：** `fmt` 只重写括号平衡的 RSX 宏体，不会修改外围 Rust 代码，包含注释的宏体也会原样保留。
- **导入别名与容错恢复：** 支持直接宏别名（如 `use gpui_rsx::{rsx as gpui_view, rsx_tw as tw};`），并保留原宏的严格模式与间距刻度（同时尊重同作用域内的 `macro_rules!` 遮蔽）。当 Rust 文件尚未写完时，括号平衡的 RSX 宏仍可提供补全和诊断，并在破损处报告 `rsx/rust-syntax`。
- **结构化诊断码：** JSON 与 LSP 诊断提供稳定错误码（如 `rsx/missing-loop-key`、`rsx/missing-required-attribute`、`rsx/missing-component-prop`）。

## 检查主题与展开代码

```sh
cargo rsx theme check --manifest-path demo/Cargo.toml
cargo rsx theme list --manifest-path demo/Cargo.toml --json
cargo rsx theme explain bg-primary --manifest-path demo/Cargo.toml
printf '<div class="flex gap-4" />' | cargo rsx expand -
```

`expand` 输出完整展开代码（含未启用共享运行时时的内联动态匹配器），支持 `--strict` 和 `--tailwind` 覆盖。多宏文件可使用 `preview --index N` 或在编辑器中悬停查看展开结果。
