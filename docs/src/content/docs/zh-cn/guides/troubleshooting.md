---
title: 问题排查
description: 使用 GPUI-RSX 时常见的解析、类型、运行时、样式和依赖问题。
---

先查看 Rust 或 `cargo rsx lint` 报告的错误，再按下面的分类排查。遇到依赖问题时，先核对[已验证的依赖组合](/gpui-rsx/zh-cn/compatibility/)，再决定是否修改 lockfile。

## 按现象定位

- **[标签与解析错误](/gpui-rsx/zh-cn/troubleshooting/parser/)**：检查闭合标签、子节点表达式和循环体的花括号。
- **[Class 诊断](/gpui-rsx/zh-cn/troubleshooting/classes/)**：排查未知 class、无效的颜色和长度，以及不支持的状态样式。
- **[条件属性](/gpui-rsx/zh-cn/troubleshooting/conditions/)**：核对 `when` 和 `whenSome` 的元组，以及 `whenClass` 的字符串字面量。
- **[ID 缺失或变化](/gpui-rsx/zh-cn/troubleshooting/identity/)**：找出循环中需要稳定 `key` 或显式 `id` 的元素。
- **[Rust 类型与所有权](/gpui-rsx/zh-cn/troubleshooting/types/)**：处理 `IntoElement` 约束、移出 `self` 的值和 Fragment 类型冲突。
- **[事件与界面更新](/gpui-rsx/zh-cn/troubleshooting/runtime/)**：界面不刷新或点击没有反应时，检查通知、回调和样式覆盖顺序。
- **[热更新](/gpui-rsx/zh-cn/troubleshooting/hot-reload/)**：如果 `dx serve --hot-patch` 没有响应修改，检查可执行文件、feature 和宏名。
- **[依赖冲突](/gpui-rsx/zh-cn/troubleshooting/dependencies/)**：检查依赖树中是否出现了多个 GPUI 版本，并确认 Rust 工具链。

## 获取帮助

提交 issue 时请包含：

- GPUI-RSX 版本。
- `cargo tree -i gpui` 中解析到的 GPUI 快照版本和 source。
- 最小 RSX 片段。
- 完整编译错误或运行时现象。
- 问题是否能在 `demo/` crate 中复现。
