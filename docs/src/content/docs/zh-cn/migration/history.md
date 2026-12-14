---
title: 从 0.10 升级到 0.14
description: 这些版本早于 Kit 1.0。新项目请按兼容性矩阵安装依赖。
---

这些版本早于 Kit 1.0。新项目请按兼容性矩阵安装依赖。

## 从 0.13 升级到 0.14

RSX 语法、生成代码与最低 Rust 版本（宏/core 为 Rust 1.88，CLI/工具库为 Rust 1.98）均不变。本版本更新了已验证的 GPUI 目标。

- **GPUI Kit 0.13.0 / GPUI Pre 0.3.16**：将依赖改为 `gpui = { package = "gpui-kit", version = "=0.13.0" }` 并刷新 `Cargo.lock`。Kit 0.13.0 需要 Rust 1.100 或更高版本，详见[兼容性](/gpui-rsx/zh-cn/compatibility/#应用的-rust-版本)。
- **异步 `gpui::open_window`**：Kit 0.13.0 返回 `Task<Result<(AnyWindowHandle, Entity<V>)>>`。把 `.expect(...)` 改为 `.detach_and_log_err(cx)`，或在 `cx.spawn` 中 await 该 Task 以处理错误。测试中先调用 `cx.run_until_parked()`，再轮询该 Task。
- **`gpui-rsx-core` 调用方**：`GPUI_SOURCE_REV` / `GPUI_COMPONENT_REV` 升级为 `gpui-pre@0.3.16` / `gpui-component@0.13.0`。

## 从 0.12 升级到 0.13

已有 RSX 视图、像素/Tailwind 间距模式与最低 Rust 版本（宏/core 为 Rust 1.88，CLI/工具库为 Rust 1.98）保持兼容。

## 依赖目标与公开契约变更

- **升级到 GPUI Kit 0.10.0 / GPUI Pre 0.3.12**：将 `Cargo.toml` 中的依赖更新为 `gpui = { package = "gpui-kit", version = "=0.10.0" }` 并重新锁定 `Cargo.lock`。注意在 Kit 0.10.0 中，`Input` 控件的退格键改为按完整 Unicode 字素簇（如组合重音、ZWJ Emoji）整簇删除。
- **`gpui-rsx-core` 语法树调用方**：`gpui_rsx_core::syntax::RsxElement` 新增公开字段 `pub args: Option<Vec<syn::Expr>>` 以表达 `<Tag(...)>` 构造参数，`GPUI_SOURCE_REV` / `GPUI_COMPONENT_REV` 同步为 `gpui-pre@0.3.12` / `gpui-component@0.10.0`。手写结构体字面量请补充 `args: None`，解构匹配可添加 `..`。
- **动态 `class` 运行时契约**：生成的运行时 class helper 改为就地修改 `gpui::StyleRefinement` 并调用 `.refine_style(&__rsx_style)`，不再通过装箱闭包重建元素。使用运行时 `class={expr}` 的元素需实现 `gpui::Styled`（所有原生 GPUI 元素及声明了 `#[style] style: StyleRefinement` 的组件均已满足）。

## 可选的新写法简化

- 对遵循 `Type::new(...)` 的组件，可将 `<Button base={Button::new("save")} ... />` 简化为 `<Button("save") ... />`（复用预配置实例时仍保留 `base={expr}`）。
- 将拼装字符串变量改为编译期展开的组合数组：`class={["flex", active && "bg-blue-500", if open { "p-4" }]}`。
- 在 `#[component]` 中使用 `#[slot]`、`#[style] style: StyleRefinement` 与单子节点零堆分配的 `#[children] child: Option<AnyElement>`。
- 等高长列表可直接使用 `<uniform_list count={rows.len()} render={...} />`，热更新工作流可使用 `cargo rsx dev [--check]` 一键预检与启动。

## 从 0.11 升级到 0.12

已有 RSX 标记、像素和 Tailwind 间距模式保持不变。宏/core 仍要求 Rust 1.88，CLI/工具库要求 Rust 1.98。

`gpui-rsx-tools::Diagnostic` 新增 `code: Option<String>` 字段。已有结构体字面量需补充 `code: None`；解构时如不使用诊断代码，可用 `..` 忽略。缺少 `code` 的旧 JSON 仍能反序列化，无分类的诊断在序列化时省略该字段。JSON 兼容不等于 Rust 源码兼容，因此本次发布为 0.12.0，而不是 0.11.1。

工具链现在识别 `use gpui_rsx::rsx as view` 等直接宏导入，并保留原宏的间距模式。外围 Rust 尚未写完时，完整宏仍可分析；词法受损的文件则禁止格式化和迁移写回。本地 `macro_rules!` 会遮蔽无路径调用，但 crate 别名和重导出不属于完整 Rust 名称解析支持。

0.12 的 Demo 使用 Kit 0.9.0 / GPUI Pre 0.3.11，大数据事故队列使用虚拟列表，原生性能采样按需启用。新增热更新诊断和探针不代表所有 Dioxus/Kit 热补丁组合都已验证；具体配置和限制见[开发重载流程](/gpui-rsx/zh-cn/performance/reload/#测量开发重载)。

## 从 0.10 升级到 0.11

已有标记可以继续使用。主要新增负间距、自定义 GPUI 路径和可选的状态更新辅助宏。

- `-mt-4`、`-ml-[8px]` 等负值 class 现在支持静态和动态写法。默认数值间距仍按像素解释。GPUI 会将负宽高与负最大尺寸限制为零，并忽略负最小尺寸；静态使用这些尺寸 class 时会给出警告。
- 如果 GPUI 依赖使用其他 crate 名称，在 `rsx.toml` 中设置 `[options] gpui-path = "your_alias"`。组件、ID、listener/update 宏和默认共享 runtime 都会使用这个路径。demo 仍将 Kit 命名为 `gpui`。
- `rsx_listener!(cx, handler)` 保留原生回调签名，由 handler 负责通知；`rsx_listener!(cx, notify, handler)` 则在 handler 正常返回后通知。使用 `notify` 时，删除对应的手动 `cx.notify()`。
- `rsx_update!(view, cx, update)` 执行同步更新，并在正常返回后通知。与 listener 搭配时，选择由 handler 负责通知的形式，避免重复通知。

[计数器示例](/gpui-rsx/zh-cn/examples/demos/)展示了两种通知写法。[开发重载流程](/gpui-rsx/zh-cn/performance/reload/#测量开发重载)会重新构建并重启应用，每次重启都会重置状态。

工具集成方还需独立处理相邻节点的诊断。静态负尺寸警告在严格模式下仍是警告。

[继续升级至当前版本](/gpui-rsx/zh-cn/guides/migration/)
