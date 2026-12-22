---
title: 迁移指南
description: 从手写 GPUI builder 链迁移，升级工具 API，并对齐 GPUI Kit 兼容目标。
---

升级已有项目时，从当前使用的版本开始阅读。新项目请看[快速开始](/gpui-rsx/zh-cn/getting-started/)。

- [把 Zed Git 依赖换成 GPUI Kit](/gpui-rsx/zh-cn/migration/kit/#zed-git-迁移到-gpui-kit)
- [调整间距刻度或迁移组件样式](/gpui-rsx/zh-cn/migration/spacing/#间距刻度状态前缀与组件迁移)
- [在现有视图中逐步引入 RSX](/gpui-rsx/zh-cn/migration/incremental/)
- [将手写 GPUI 改成 RSX](/gpui-rsx/zh-cn/migration/builder/)
- [从 0.10 逐步升级至 0.14](/gpui-rsx/zh-cn/migration/history/)
- [查阅更早的 Git 和 crates.io 迁移记录](/gpui-rsx/zh-cn/migration/legacy/)
- [核对迁移结果](#检查清单)

## 从 0.15.x 升级到 0.16.0（未发布）

升级后运行 `cargo rsx lint`。若遇到 `rsx/conflicting-attribute`，单值属性只保留需要的值，`base` 和原生构造参数二选一。旧版可能静默丢弃另一个表达式。详见[属性规则](/gpui-rsx/zh-cn/reference/api/)。

如果 `[line-height]` 和 `[spacing]` 使用同名键，请核对 `leading-*` 的渲染结果，现在它优先使用专用行高。只有切换间距刻度时才需要预览 `cargo rsx migrate`，升级本身无需切换刻度。

## 从 0.14.x 或 0.15.x 升级的通用步骤

### 更新应用

先备份清单、锁文件、配置和源码，再按[兼容性矩阵](/gpui-rsx/zh-cn/compatibility/)更新依赖，同步升级 [CLI 和编辑器扩展](/gpui-rsx/zh-cn/guides/tooling/)。Kit 1.1.0 使用官方 `gpui 0.3.0`，不要再添加 `gpui-pre` 引擎。

- 同时导入 `gpui::*` 和 `gpui::prelude::*` 导致派生宏冲突时，显式写 `#[derive(gpui::IntoElement)]`。
- 如果把 `gpui` 改名为 `engine`，请在 `rsx.toml` 的 `[options]` 下保留 `gpui-path = "::engine"`。
- 静态 class 和默认内联方式无需调整。如果大量动态 class 需要共享运行时，在 crate 根调用一次 `gpui_rsx::rsx_runtime!();`，并在 `[options]` 下设置 `dynamic-runtime = "rsx_runtime"`。

### 验证与回退

在应用目录执行以下命令。`cargo check` 会刷新锁文件，`doctor` 应只列出一个 `gpui@0.3.0` 引擎。

```sh
cargo check
cargo rsx doctor --manifest-path Cargo.toml
cargo rsx lint --json
cargo rsx fmt --check
```

`--write` 校验输入和输出后逐个替换文件。迁移中断时，先核对已经写入的文件，再决定重试范围。重复转换间距单位会改变尺寸。要回退，请一并恢复备份的文件，并装回原版本的 CLI 和编辑器扩展。

**兼容约定。** 宏语法不变，公开 AST 未增加必填字段，现有结构体字面量可以继续使用。表达式仍采用 `syn 2`，匹配非穷尽枚举时保留 `_` 分支。使用 core 根入口、`syntax`、`queries` 和 `analyze_semantics`，隐藏的 codegen 路径暂时保留，属于实验接口。诊断码、级别和 UTF-8 字节范围不变。lint JSON 保留 `ok`、`diagnostics`、从 1 开始的字符列以及可选的 `code` 和 `suggestion`。LSP 位置从 0 开始，列按 UTF-16 计算。热补丁、静态预览还原度和性能测量仍属实验能力。

## 检查清单

- [ ] 当前 Kit 正式版本命名为 `gpui`，并使用配套快照。
- [ ] 启动使用 `gpui::application()`、`gpui::init(cx)` 和 `gpui::open_window(...)`。
- [ ] 应用项目提交了 `Cargo.lock`。
- [ ] 通过 `gpui::component` 导入组件，共享同一份 GPUI 实例。
- [ ] 新 RSX 模块引入了 `gpui_rsx::rsx`。
- [ ] 重复的有状态元素有 `key={...}` 或显式 `id={...}`。
- [ ] 迁移后的视图通过 `cargo check`。
- [ ] 状态变化后仍然调用 `cx.notify()`。
