---
title: 兼容性
description: GPUI Kit、gpui-pre、gpui-component、Rust 工具链与自定义依赖别名的兼容性说明。
---

GPUI-RSX 当前的主要验证目标是 **GPUI Kit** 及其锁定的 `gpui-pre` 快照（由 Longbridge 发布的 Zed GPUI 快照系列，版本号与官方 `gpui` crate 相互独立）。

宏与 core crate 本身不依赖 GPUI 运行时。将 `gpui-kit` 重命名为 `gpui` 可以让 RSX 展开代码与 GPUI derive 宏自然对齐。

<!-- gpui-rsx:compat:start -->
### 已验证的兼容版本

| GPUI-RSX | GPUI Kit | GPUI snapshot | Component |
| --- | --- | --- | --- |
| `0.13.0` | `0.13.0` | `gpui-pre@0.3.16` | `gpui-component@0.13.0` |

此矩阵来自 demo/Cargo.lock。Kit 统一提供 GPUI、组件和资源；以下 Cargo 别名保留 RSX 展开所需的 gpui:: 路径。请提交应用的 lockfile。

```toml
[dependencies]
gpui = { package = "gpui-kit", version = "=0.13.0" }
gpui-rsx = "0.13.0"
```
<!-- gpui-rsx:compat:end -->

### 应用的 Rust 版本

GPUI Kit 0.13.0 需要 **Rust 1.100 或更高版本**。它使用的 `gpui-pre` 0.3.16 快照调用了 Rust 1.100 才稳定的 `str::trim_prefix`。`gpui-pre` 没有声明 `rust-version`，所以旧版编译器不会提示最低版本，而是在 `gpui-pre-macros` 中报 `E0658` 错误。`gpui-rsx` crate 本身仍支持 Rust 1.88。

## 验证范围

| 目标 | 验证方式 | 覆盖范围 |
| --- | --- | --- |
| **上方锁定的 Kit 快照** | Linux / macOS CI 中的生成 API 合约、demo 构建、测试与 doctest | 完整的已映射 GPUI 方法面与文档中的 Kit 集成 |
| **改名后的 Kit 依赖** | demo CI 中的独立 fixture（无 `gpui` 别名） | 自定义 `gpui-path`、组件、ID、Fragment、内联动态 class 与共享运行时 |
| **官方 `gpui = "=0.2.2"`** | 独立 macOS fixture，共用核心回归用例 | key、组件默认值、Fragment、事件、身份标识与状态更新（不覆盖完整 API 表） |
| **其他版本、来源或后端** | 本矩阵未覆盖 | 接入前请自行验证依赖图、生成代码与运行时行为 |

:::note[无运行时依赖 ≠ 兼容任意版本]
宏 crate 不依赖 GPUI 运行时，并不代表生成的代码能适配每一个 GPUI 版本。请保留默认的 `gpui` 别名（或配置 `gpui-path`）、导入所需 trait 并匹配组件构造方式。`doctor` 与 `check-gpui` 仅检查解析后的依赖图，不能替代编译器类型检查或应用测试。
:::

排查未验证组合的问题时，建议先用上方锁定组合建立可运行基线，再逐项调整依赖。

## 已有依赖别名

推荐直接使用 `gpui = { package = "gpui-kit", ... }`。如果项目已经把依赖命名为其他名称（如 `engine`），有两种适配方式：

### 方式一：在 crate 根部声明别名

```toml title="Cargo.toml"
[dependencies]
engine = { package = "gpui-kit", version = "=0.13.0" }
```

```rust title="src/main.rs"
extern crate engine as gpui;
```

默认配置下，每个使用 RSX 的 binary、example 或集成测试 target 都需要在各自的 crate 根部声明该别名。

### 方式二：在 `rsx.toml` 中配置 `gpui-path`

```toml title="rsx.toml"
[options]
gpui-path = "::engine"
```

- 统一覆盖标记、组件、自动 ID、动态 key、`rsx_listener!`、`rsx_update!` 与 `rsx_runtime!()` 中的生成路径。
- 支持 crate 根部重导出路径（如 `crate::ui`），但每个 target 都必须提供相同导出。
- 路径不能包含泛型参数，也不能以 `self` 或 `super` 开头。
- 显式调用 `rsx_runtime!(::other_engine)` 优先级高于此配置。
- 启用自定义 `gpui-path` 后，`#[component]` 函数通过 `ViewElement` 实现 `IntoElement`；使用旧版 `Component` trait 的 GPUI 0.2.x 仅支持默认的 `gpui` 依赖名。

:::tip[自动追踪首次新增的 `rsx.toml`]
宏展开会自动追踪已存在的 `rsx.toml`。如果希望在新增配置文件后无需改动 Rust 源码即触发重编译，可在包中添加 `build.rs`：

```rust title="build.rs"
fn main() {
    println!("cargo:rerun-if-changed=rsx.toml");
}
```

当追踪文件不存在时 Cargo 会重复触发构建脚本；若需临时关闭配置，保留一个空的 `rsx.toml` 即可。
:::

用户表达式、显式 prop 类型与 GPUI 自身的 derive 宏仍沿用各自的导入规则（例如上游 `#[derive(engine::IntoElement)]` 仍可能引用 `gpui::`）。可运行下方 fixture 验证无 `gpui` 别名场景：

```bash
cargo +1.100.1 test --manifest-path tests/fixtures/gpui-renamed/Cargo.toml --target-dir demo/target
```

## 当前 Demo 矩阵

| 项目 | 说明 |
| --- | --- |
| 渲染后端 | Kit 默认的 `gpui-pre`（来自 crates.io） |
| GPUI-RSX 根 crate MSRV | `1.88.0` |
| Demo Rust 工具链 | `1.100.1` |
| Demo 检查命令 | `cargo +1.100.1 check --manifest-path demo/Cargo.toml --bins --locked` |

根 crate 的 MSRV 与 demo 工具链分开管理；参与宏本身开发时无需安装 GPUI 平台图形依赖。

## 官方 GPUI 0.2.2 回归检查

独立的 macOS fixture 针对 `gpui = "=0.2.2"`（启用 `font-kit`、`runtime_shaders`、`test-support` 与 `tailwind-scale`）验证动态字符串 key、组件数值默认值、混合根节点 Fragment、监听器签名、身份标识与显式状态更新：

```bash
cargo test --manifest-path tests/fixtures/gpui-0.2.2/Cargo.toml
```

## 保持单一 GPUI 类型身份

统一通过 Kit 的 `gpui::component`、`gpui::base` 与 `gpui::platform` 导入类型：

- 打开窗口前调用 `gpui::init(cx)`。
- 使用 `gpui::open_window(...)` 挂载根视图。
- 通过 `application().with_assets(gpui::assets::Assets)` 加载图标资源。

不要同时混用旧的 Zed Git `gpui`、`gpui_platform` 或独立 Git 组件库——不同 crate 实例会产生互不兼容的同名 Rust 类型。运行以下命令检查依赖树中是否只有唯一引擎实例：

```bash
cargo xtask check-gpui
cargo tree --manifest-path demo/Cargo.toml --locked -i gpui-pre
```

## 同步更新版本

跟随 GPUI Kit 正式版本升级。兼容性工作流会自动选取 crates.io 上最新的非撤回 Kit 版本，同步更新 demo 锁定版本、lockfile、API 表、快照、规范及本页矩阵。GPUI Fast 为可选后端，当前矩阵默认验证 `gpui-pre` 后端。
