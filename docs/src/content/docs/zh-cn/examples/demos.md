---
title: 可运行示例
description: 浏览并运行十个内置原生 GPUI 桌面示例，从极简计数器到十万行级多栏控制台。
---

仓库的 `demo/` crate 内置了**十个可直接运行的原生 GPUI 桌面应用**，全部锁定在已验证的 GPUI Kit 依赖组合上。新手可以从 `starter` 或 `counter` 入手，进阶开发者可直接查看 `incident_console` 的模块化架构。

## 运行任意示例

在仓库根目录执行（将 `counter` 替换为下表中的任意二进制名称）：

```sh
cargo +1.100.1 run --manifest-path demo/Cargo.toml --bin counter --locked
```

> `demo/` 锁定 Rust `1.100.1`。构建前请确认已安装当前操作系统的原生图形编译依赖，详见[兼容性](/gpui-rsx/zh-cn/compatibility/)。

## 示例总览

| 二进制名称 | 难度 | 交互体验 | 重点展示的 API |
| --- | --- | --- | --- |
| `starter` | 入门 | 运行 README 中的极简计数器 | 最小完整应用启动、原生 `Button`、`rsx_listener!` |
| `hello` | 入门 | 打开极简欢迎视图 | 静态 RSX、语义主题色、显式像素间距 |
| `counter` | 入门 | 递增、递减与重置计数 | `rsx_listener!`、`rsx_update!`、条件 class、禁用态按钮 |
| `palette` | 入门 | 对比色板与对应 class 名称 | 动态 class 表达式与颜色工具类 |
| `task_list` | 进阶 | 勾选完成与重新打开单个任务 | 循环中带 `key` 的有状态控件、捕获 ID、派生统计 |
| `component` | 进阶 | 输入文本并触发弹窗 | Kit `Button` / `Input` / `Popover`、`#[component]`、子节点传递 |
| `syntax_gallery` | 进阶 | 切换条件、反转列表并滚动浏览 | Fragment、展开子节点、带 key 循环、状态变体、负外边距、`<svg>` / `<img>` / `<canvas>` |
| `api_surface` | 进阶 | 切换条件样式并悬停触发分组状态 | Flex 别名、无障碍属性、Tooltip、Group 状态 |
| `project_dashboard` | 实战 | 筛选任务、切换密度、新增跟进项 | 共享 `rsx.toml` 令牌、选中项校准、空状态恢复 |
| `incident_console` | 实战 | 筛选 10 万行队列、分配负责人、注入信号 | 模块化多栏面板、`<uniform_list>`、共享动态运行时、事件时间线 |

## `demo/` 中的亮点实践

- **状态辅助宏（`counter`）：** 常规操作使用 `rsx_listener!(cx, notify, ...)` 自动通知重绘，重置逻辑使用 `rsx_update!` 将多步修改合并为一次通知；直接手写 `cx.listener(...)` 同样完全支持。
- **共享主题配置（`demo/rsx.toml`）：** 启用了 `gpui-component` 主题预设与 `dynamic-runtime = "rsx_runtime"`。小型示例直接使用语义主题色，两个控制台应用则复用自定义项目令牌。
- **负外边距与 Fragment（`syntax_gallery`）：** 演示了 `rsx_fragment!` 子节点展开，以及用负外边距实现的叠层头像效果。

## 无窗口自动化测试

无需打开桌面窗口即可验证模型流转、真实 GPUI 布局、元素身份、回调与编译失败诊断：

```sh
cargo +1.100.1 test --manifest-path demo/Cargo.toml --lib --bins --tests --locked
cargo +1.100.1 test --manifest-path demo/Cargo.toml --doc --locked
```

> `api_contract`、`generated_api_contract` 与 `semantics_contract` 属于编译期合约测试目标，不是交互式图形示例。

如需了解开发期的快速重载循环，请参阅[测量开发重载](/gpui-rsx/zh-cn/performance/reload/#测量开发重载)。
