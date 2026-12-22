---
title: 事故响应控制台
description: 剖析多栏原生 GPUI-RSX 桌面应用的模块化架构、十万行虚拟化队列与事件时间线设计。
---

**事故响应控制台（Incident Console）** 是仓库内置的完整原生 GPUI 运维面板示例。它基于纯本地确定性样本数据，完整演示严重级别筛选、负责人指派、生命周期流转、10 万行级虚拟化列表与事件时间线。

![事故响应控制台截图，展示事件队列、运行指标与选中事故的详情面板](/gpui-rsx/incident-console.webp)

## 本地运行

在仓库根目录使用锁定的 demo 工具链启动：

```bash
cargo run --manifest-path demo/Cargo.toml --bin incident_console --locked
```

> 想直接压测大规模列表虚拟化？可在启动时设置 `RSX_DEMO_ROWS=100000`，或在应用内点击 `1k` / `10k` / `100k` 切换数据量。

初始窗口尺寸为 `1320 × 820`，由导航侧栏、事故队列与详情检查器三栏协同组成。

## 核心交互一览

| 区域 | 交互行为 |
| --- | --- |
| **范围切换** | 在活跃、未分配与历史事故之间切换 |
| **严重级别** | 按 Critical、High、Medium 筛选当前队列 |
| **排序方式** | 在“影响客户数”与“最新信号时间”之间切换 |
| **自动化开关** | 暂停或开启模拟信号的自动指派与自动调查 |
| **生命周期** | 推动事故在 `Triggered` → `Investigating` → `Monitoring` → `Resolved` 间流转 |
| **时间线** | 查看选中事故的告警、操作、恢复与备注事件流 |
| **信号模拟** | 无外部服务依赖，一键注入确定性生产告警信号 |

## 模块化目录结构

遵循[最佳实践](/gpui-rsx/zh-cn/guides/best-practices/#按工作流组织视图)的建议，代码按**业务工作流边界**拆分，而不是把每个小按钮都拆成独立文件：

```text
demo/src/bin/incident_console/
├── main.rs         仅负责窗口启动
├── domain.rs       事故类型与生命周期状态机规则
├── model.rs        派生状态快照与业务变更方法
├── sample_data.rs  初始数据与确定性模拟信号
├── view.rs         顶层三栏组合与头部统计指标
├── sidebar.rs      范围导航、自动化开关与历史控制
├── queue.rs        筛选栏与虚拟化事故列表
├── details.rs      概览操作按钮与事件时间线
└── tests.rs        指标、生命周期、模拟与空状态恢复测试
```

## 关键架构实践

### 1. 派生视图快照

`view.rs` 从缓存的快照读取侧栏统计值。队列从同一份快照读取排序后的索引。详情面板按事故 ID 查找记录，所以切换排序时仍能查看同一条事故。下面省略了标题栏和指标区：

```rust
let snapshot = self.snapshot();
let selected = self.selected_incident();
let sidebar = sidebar::render(self, &snapshot.stats, cx);
let queue = queue::render(self, cx);
let details = details::render(self, selected, cx);

rsx! {
    <div class="size-full flex bg-demo-canvas">
        {sidebar}
        <main class="flex flex-1 min-w-0">
            {queue}
            {details}
        </main>
    </div>
}
```

### 2. 数据驱动控件与带 `key` 循环

筛选按钮直接基于静态选项数组生成，用 `key` 维持稳定身份，并用 `rsx_listener!(cx, notify, ...)` 自动完成重绘通知：

```rust
{for filter in SeverityFilter::OPTIONS.iter() {
    <button
        key={filter.label()}
        class="px-10 py-6 rounded-md cursor-pointer"
        hoverClass="bg-demo-raised"
        onClick={rsx_listener!(cx, notify, {
            let filter = *filter;
            move |view, _, _window, _cx| {
                view.set_severity_filter(filter);
            }
        })}
    >
        {filter.label()}
    </button>
}}
```

### 3. 十万行级虚拟化队列

`queue.rs` 用 GPUI 的 `uniform_list` 渲染行高为 `72px` 的等高列表。回调拿到的 `range` 是筛选后队列中的位置范围。先查出对应的原始记录，再交给 `render_row`：

```rust
let snapshot = view.snapshot();
range
    .filter_map(|index| {
        let position = *snapshot.visible_indices.get(index)?;
        let incident = view.incidents().get(position)?;
        Some(render_row(view, incident, cx))
    })
    .collect()
```

选中一行或切换详情标签时会复用快照。筛选条件、排序方式或数据变化时才会重新计算。想知道每帧实际构建多少行，可以按[原生列表采样](/gpui-rsx/zh-cn/performance/native/)的步骤测量。

### 4. 统一设计令牌与空状态闭环

- **设计令牌：** `bg-demo-canvas`、`bg-demo-surface`、`text-demo-muted` 等共享视觉语义全部定义在 `demo/rsx.toml` 中。
- **空状态恢复：** 筛选无结果时提供 **Reset filters** 快捷恢复；活跃队列为空时提供 **Simulate incident** 一键注入新信号。

## 运行测试与查看源码

```bash
cargo test --manifest-path demo/Cargo.toml --bin incident_console --locked
```

欢迎在 GitHub 浏览[完整源码](https://github.com/wsafight/gpui-rsx/tree/main/demo/src/bin/incident_console)，或返回[可运行示例](/gpui-rsx/zh-cn/examples/demos/)查看更轻量的单项示例。
