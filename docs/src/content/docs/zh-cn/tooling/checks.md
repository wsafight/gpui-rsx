---
title: 检查、格式化与展开
description: 在 CI 中先检查宏，不写入文件。确认需要修改源码时再用 `fmt --write`。
---

在 CI 中先检查宏，不写入文件。确认需要修改源码时再用 `fmt --write`。

## Lint 检查与格式化

```sh
cargo rsx lint --deny-warnings
cargo rsx lint --min-severity warning --a11y --json
cargo rsx lint --fix --dry-run
cargo rsx fmt --check
cargo rsx fmt src/main.rs --diff
cargo rsx fmt src/main.rs --write
```

- **工作区感知：** `lint` 自动遍历 workspace 成员并读取各自包的 `rsx.toml` 与 `tailwind-scale` feature（可用 `--tailwind` 强制覆盖）。`--quiet` / `-q` 仅显示错误，但 `--deny-warnings` 仍会对被过滤的警告返回失败状态；传 `--a11y` 可开启可选的无障碍与静态对比度检查。
- **差异预览与安全修复：** `fmt --diff`、`migrate --diff` 与 `lint --fix --dry-run` 仅输出统一 diff 而不写盘；`lint --fix` 仅自动修复无歧义项（如 class 拼写错误或裸文本），并保留逐文件原子写回。
- **无侵入格式化：** `fmt` 只重写括号平衡的 RSX 宏体，不会修改外围 Rust 代码，包含注释的宏体也会原样保留。
- **导入别名与容错恢复：** 支持直接宏别名（如 `use gpui_rsx::{rsx as gpui_view, rsx_tw as tw};`），并保留原宏的严格模式与间距刻度（同时尊重同作用域内的 `macro_rules!` 遮蔽）。当 Rust 文件尚未写完时，括号平衡的 RSX 宏仍可提供补全和诊断，并在破损处报告 `rsx/rust-syntax`。
- **结构化诊断码：** JSON 与 LSP 诊断提供稳定错误码（如 `rsx/conflicting-attribute`、`rsx/missing-loop-key`、`rsx/missing-required-attribute`、`rsx/missing-component-prop`）。

## 静态 Inspector、性能预算与工作区重构

```sh
cargo rsx inspect src/main.rs
cargo rsx perf --check --baseline perf-baseline.json --json
cargo rsx refactor references UserCard --manifest-path Cargo.toml
cargo rsx refactor rename-token brand accent --manifest-path Cargo.toml
cargo rsx stories --check --manifest-path demo/Cargo.toml --theme light --width 420
cargo rsx visual compare baselines/card.ppm actual/card.ppm --diff-output diff.png
```

- **静态 Inspector 与性能预算：** `inspect` 说明元素展开的 GPUI 调用、静态样式覆盖顺序、自动 ID 触发原因、`key` 是否生效与 class 处理路径；`perf --check` 按默认预算或 `--baseline` 基线检查动态 class 与嵌套循环回归。
- **工程级安全重构：** `refactor` 支持查找组件引用并预览或写回（`--write`）组件、属性和主题 Token 重命名，保留显式别名并在存在同名歧义时停止写回。
- **组件工作台与视觉回归：** `stories` 启动真实 GPUI 窗口切换主题、状态与宽度预设；`visual compare` / `approve` 管理固定规格下的基准截图与 PNG 差异图。

## 检查主题与展开代码

```sh
cargo rsx theme check --manifest-path demo/Cargo.toml
cargo rsx theme list --manifest-path demo/Cargo.toml --json
cargo rsx theme explain bg-primary --manifest-path demo/Cargo.toml
cargo rsx theme references brand --manifest-path Cargo.toml
cargo rsx theme unused --manifest-path Cargo.toml
cargo rsx theme audit --manifest-path Cargo.toml
printf '<div class="flex gap-4" />' | cargo rsx expand -
```

`expand` 输出完整展开代码（含未启用共享运行时时的内联动态匹配器），支持 `--strict` 和 `--tailwind` 覆盖。多宏文件可使用 `preview --index N` 或在编辑器中悬停查看展开结果。
