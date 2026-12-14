---
title: 早期版本迁移
description: 本页仅供维护早期应用时查阅。新项目请勿沿用这些依赖版本。
---

本页仅供维护早期应用时查阅。新项目请勿沿用这些依赖版本。

## 从 0.9 升级到 0.10

根 Fragment 中包含 `for` 循环或 `{...spread}` 时，现在
展开为 `Vec<AnyElement>`；此前会生成装着迭代器的 `vec!`，混合子节点时无法编译。用
`#[deprecated]` 标记的组件现在在使用处给出警告，而不是在其生成代码内部报警。

类型为 `Rc<dyn Fn...>` 的 `#[component]` 属性现在与 `Box<dyn Fn...>` 属性及 GPUI 事件 setter
一样接收 `impl Fn... + 'static`，`on_press={|_, _, _| ...}` 可自动推导参数。原先传入已有
`Rc` 回调的代码改为转发：

```rust
<Row on_select={{ let on_select = on_select.clone(); move |item, w, cx| on_select(item, w, cx) }} />
```

组件构造函数与 `base` 表达式仅在同时实现 `InteractiveElement` 和 `Element` 时自动注入 ID。
返回原生元素的函数仍获得自动 ID；gpui-component 的 `Button` 和名为 `on_click` 的回调属性
保留自身 setter。泛型与不透明返回类型须暴露所需约束，详见 [ID 与 Key](/gpui-rsx/zh-cn/usage/ids/)。

宽松模式下，静态 CSS 专属 class（`z-*`、`space-x-*`、`space-y-*`、`divide-*`、
`transition*`、`duration-*`、`ease-*`、`delay-*`、`animate-*`）现在会警告并忽略，不再透传
为扩展方法。如果扩展 trait 实现了这些方法，将 `class="z-10"` 改为显式 flag `z_10`，
或在 `base={...}` 中调用。严格模式下这些 class 会报错。

`gpui-rsx-tools` 集成方需要注意的破坏性变更：

- `Diagnostic::severity` 由 `String` 改为 `DiagnosticSeverity` 枚举，JSON 输出保持不变（`"error"`、
  `"warning"`、`"information"`）。需要字符串时使用 `severity.as_str()` 或 `to_string()`；该枚举为
  `#[non_exhaustive]`，匹配时需要兜底分支。
- 整文件分析（`analyze_rust`、`analyze_rust_document`、`update_rust_document`）现在包含嵌套在其他
  宏内部的 RSX 宏。`macro_calls` 仍只返回互不重叠的顶层调用；需要全部调用时使用
  `nested_macro_calls`，用 `call_at` 查找某个偏移处最内层的调用。
- `report_body` 一次解析即返回诊断、展开结果和预览。`BodyReport` 为 `#[non_exhaustive]`，请读取
  字段而不要自行构造。它的展开结果与新增的 `expand_summary` 一样省略动态 class helper，`expand`
  仍输出完整代码。

CLI 会以退出码 2 拒绝命令不使用的选项（例如 `lint --port`），`lint` 会检查显式指定的任意扩展名
文件。工具会自行识别 `gpui-rsx` 的 `tailwind-scale` feature，启用该 feature 的项目不再需要
`--tailwind`。

`RustAnalysis` 新增 `components` 与 `class_tokens` 字段。使用 `RustAnalysis::default()`
与字段更新，或直接调用 `analyze_rust_document`，避免逐项列出结构体字段。class token 偏移
仍是 UTF-8 字节，可复用分类与颜色结果。`update_rust_document` 的 mode 必须与上次一致；
配置变更应完整分析。

动态整数 key 改为 GPUI 命名整数表示。如其他代码读取或持久化旧的格式化 ID，请显式指定
`id`；key 仍依赖源码位置，不保证编辑前后身份一致。

`convert(source)` 保留原像素宏体输出。要保留 Tailwind 数值，将
`ConversionOptions::default().tailwind` 设为 `true` 并调用 `convert_with_options`，
此时 `rsx` 字段包含完整 `rsx_tw!` 表达式。WASM 新增 `analyze_with_theme` 与
`convert_with_options`，原有导出保留。

转换器现在原样保留 `{items}`、`{item.title}` 等简单表达式，不再给出需要手动转换的诊断。
这里只检查语法，仍须核对 Rust 类型和所有权。集合子节点可能需要 `{...items}` 或 `{for ...}`；
保留 `{items}` 不代表已把 JavaScript 的渲染语义转换为 GPUI 子节点。调用、运算符、索引、
可选链和事件处理仍会给出人工检查诊断。

## 从 0.8 升级到 0.9

0.9 版本以 GPUI Kit 0.8.1 为兼容目标，默认间距仍按像素解释；现有 RSX
语法和自动 ID 行为保持一致。工具集成应使用 `gpui-rsx-core` 根导出或 `syntax`
模块，将结构体字面量改为 `ClassMode::builder()`、`Theme::builder()` 和
`MacroOptions::new().with_*()`。多次传递 `ClassMode` 时显式 `clone()`，Theme
通过 `Arc<Theme>` 共享；语法、class 结果和 token 枚举的匹配需要兜底分支。

`gpui-rsx-tools` 默认不再启用 SWC 转换器。调用转换器的库需要显式开启
`features = ["convert"]`；CLI 和 WASM Playground 已开启。格式化、lint 和预览
无需 SWC。

`rsx.toml` 新增 `text-size`、`line-height`、`opacity` 和 `shadow` 分区。
透明度使用 `"0.6"` 或 `"60%"`，阴影使用 `{ expr = "..." }`。重复键以及冲突的
`text-size-*` class 会报告配置错误。`cargo rsx theme check/list/explain` 支持
`--json`，校验失败退出码为 1，命令用法错误为 2。

LSP 声明增量同步（`change: 2`）与语义 token；仍支持全文替换，范围编辑按
UTF-16 位置依次应用，未修改的宏复用诊断结果。同一次 RSX 调用中的动态 class
共享一个 helper，各属性仍独立求值并调用自己的未知 class 处理器。

## 0.5.x / crates.io GPUI 0.2.2 到 0.6.0 / Zed Git GPUI

GPUI-RSX `0.6.x` 目标是 Zed 仓库中的 GPUI，而不是 crates.io 的 `gpui = "0.2.2"` 包。

Zed git 依赖仍会把 package version 显示为 `gpui v0.2.2`，但 API 面与 crates.io release 不同。这会影响 `flex_grow_1`、`flex_shrink_1`、对齐 helper、桌面尺寸工具类和新的启动路径等生成调用。

## 替换依赖

迁移前：

```toml
[dependencies]
gpui = "0.2.2"
gpui-rsx = "0.5"
```

迁移后：

```toml
[dependencies]
gpui = { git = "https://github.com/zed-industries/zed" }
gpui_platform = { git = "https://github.com/zed-industries/zed", features = ["font-kit", "runtime_shaders", "wayland", "x11"] }
gpui-rsx = "0.6"
```

应用项目应提交 `Cargo.lock`，固定实际解析到的 Zed revision。

如果应用也依赖 `gpui-component`，直接依赖的 `gpui` 和 `gpui_platform` 应与 `gpui-component` 解析到的 source 和 revision 保持一致。混用 bare Zed git 和另一份 pinned `rev` 容易生成重复 GPUI crate，导致组件类型不兼容。

## 更新应用启动方式

迁移前：

```rust
Application::new().run(|cx: &mut App| {
    cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| MyView));
});
```

迁移后：

```rust
use gpui_platform::application;

application().run(|cx: &mut App| {
    cx.open_window(WindowOptions::default(), |_, cx| {
        cx.new(|_| MyView)
    }).unwrap();
    cx.activate(true);
});
```

## 验证依赖图

仓库 demo crate 是一个已知可用的集成目标：

```bash
cargo check --manifest-path demo/Cargo.toml --bins --locked
cargo tree --manifest-path demo/Cargo.toml --locked -i gpui
cargo xtask check-gpui
```

如果 `cargo tree` 显示 `git+https://github.com/zed-industries/zed#...`，即使 package version 是 `0.2.2`，项目也在使用 Zed git GPUI。
