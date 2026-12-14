---
title: Class 展开与运行时匹配
description: 区分直接展开的方法调用和运行时匹配，判断何时需要在整个 crate 内共享匹配器。
---

区分直接展开的方法调用和运行时匹配，判断何时需要在整个 crate 内共享匹配器。

## 优先使用静态 Class 字符串

稳定 UI 结构使用字面量 `class`：

```rust
rsx! {
    <div class="flex flex-col gap-4 p-4 bg-white border border-gray-200 rounded-md" />
}
```

字面量 class 没有运行时 parser 成本，也能让 strict 模式给出更有用的编译期诊断。

## 保持条件 Class 可编译期优化

如果 `class={...}` 内部的 `if` 或 `match` 每个分支都是字符串字面量，宏可以直接优化：

```rust
rsx! {
    <div class={if active { "bg-blue-500 text-white" } else { "bg-gray-100 text-gray-900" }} />
}

rsx! {
    <div class={match state {
        State::Ready => "border-green-500",
        State::Error => "border-red-500",
        _ => "border-gray-300",
    }} />
}
```

这个优化只作用于传给 `class` 的表达式。如果先把结果赋值给变量，宏看到的就是运行时表达式，会使用动态 matcher。

## format 模板的静态首尾

`class={format!("p-{} bg-red-500", n)}` 在编译期展开 `bg-red-500`，仅动态部分进入
运行时 matcher。原 `format!` 仍求值一次，保留命名参数与格式选项，因此仍会分配 String。
首个动态 token 之前、最后一个动态 token 之后的完整静态 class 可以优化。
动态 token 之间的静态 class 保留运行时处理，因为插值结果可能包含空格；应用顺序与副作用保持一致。

## 谨慎使用动态 Class

动态 class 适合 class 字符串确实必须运行时组装的情况：

```rust
let class_name = format!("w-[{}px] bg-{}", width, tone);

rsx! {
    <div class={class_name} />
}
```

这条路径会生成运行时 matcher 来处理 class token。它支持常见布局、间距、尺寸、颜色、透明度、排版、边框、任意长度和任意颜色，但这些仍然是在 render 期间执行的工作。

如果值本来就是 Rust 表达式，优先使用直接 GPUI 属性：

```rust
rsx! {
    <aside class="flex flex-col min-w-0" w={px(self.sidebar_width)} />
}
```

少量状态变体优先使用 `when` 或 `whenClass`：

```rust
rsx! {
    <button
        class="px-3 py-2 rounded-md"
        whenClass={(selected, "bg-blue-500 text-white")}
        whenClass={(!selected, "bg-gray-100 text-gray-900")}
    >
        {label.as_str()}
    </button>
}
```

## 共享动态 Class Runtime

默认情况下，每次使用动态 class 的宏调用都会生成自己的匹配 helper。调用点较多时，
可以在 crate 根生成一次：

```rust title="src/lib.rs"
gpui_rsx::rsx_runtime!();
```

在当前包的配置中启用：

```toml title="rsx.toml"
[options]
dynamic-runtime = "rsx_runtime"
```

生成的公开模块包含 `px` 与 `tailwind` 两个 helper，均作用于 GPUI 的
`StyleRefinement`，不同元素类型也复用同一份编译结果。`rsx!` 和 `rsx_tw!`
按间距刻度选择 helper。已有样式、每个元素的 `onUnknownClass` 回调和严格模式
行为保持一致；`rsx.toml` 中的静态 token（颜色 hex、圆角、间距、字号、行高、透明度）
也会编入共享 matcher，而状态变体与依赖渲染期 `cx` 的表达式 token 仍需使用静态字符串。
此设置减少编译工作，动态字符串在渲染时仍需解析。

库内部使用 `crate::rsx_runtime`；同一包的 integration test、example 和 bin
自动引用库中的模块，也支持自定义 `[lib].name`。仅含 bin 的包需要在每个使用
动态 class 的目标根部调用 `rsx_runtime!()`，包括独立的 integration test 和 example。
显式配置 `dynamic-runtime = "crate::rsx_runtime"` 总是使用当前目标；
`"::my_library::rsx_runtime"` 可直接指定已有模块。GPUI 使用其他依赖名时，
将路径传给宏：`gpui_rsx::rsx_runtime!(my_gpui);`。

0.10 中此优化为可选功能，未配置时保持原行为。lint 与 LSP 会在未配置共用 runtime
时为动态 class 给出 information 级建议。

本机 macOS ARM64 / Rust 1.99.1 测量：50 个公开函数各含一个 `class={classes}`，
使用仓库的 GPUI stub。预先编译依赖，关闭增量编译，每次仅触碰应用源码后测量
一次对应命令：

| 项目 | 内联 helper | 共用 runtime |
| --- | --- | --- |
| `cargo check` | 2.180 s | 0.259 s |
| Debug 构建 | 4.112 s | 0.386 s |
| Release 构建 | 12.841 s | 0.885 s |
| Debug `.rlib` | 11.86 MB | 2.06 MB |

此比较仅测生成代码的编译成本。真实应用的冷构建还包含 GPUI 等依赖，整体提升比例会不同。
