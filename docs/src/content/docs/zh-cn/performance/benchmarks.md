---
title: 宏展开与编辑器基准
description: 这些历史数据只反映特定版本的单项耗时，不能用来推算完整应用的构建时间。
---

这些历史数据只反映特定版本的单项耗时，不能用来推算完整应用的构建时间。

## 0.9 开发测量

macOS ARM64、Rust 1.99.1 下的短时 Criterion 测量（10 个样本、预热和测量各 1 秒）
得到以下斜率估计值：

| 场景 | 优化前 | 优化后 |
| --- | --- | --- |
| 静态 dashboard 宏展开 | 66.8 µs | 66.7 µs |
| 单个动态 class 属性 | 489 µs | 477 µs |
| 同次宏调用内四个动态 class 属性 | 1.99 ms | 0.495 ms |
| 分析 80 个宏 / 复用 79 个未修改宏体 | 1.00 ms（完整分析） | 223 µs（复用） |

这些是本地微基准，不代表整个项目的冷编译时间。复用分析的 95% 置信区间约为 199–268 µs。
早期增量分析仍扫描 Rust token，只跳过未修改 RSX 宏体的解析。动态 helper 在单次宏调用内共享，
各属性仍保留独立的表达式求值和未知 class 回调。

```bash
cargo bench -p gpui-rsx-tools --bench analysis --no-default-features -- \
  --sample-size 10 --warm-up-time 1 --measurement-time 1
cargo bench -p gpui-rsx-core --bench expansion -- \
  --save-baseline before09 --sample-size 10 --warm-up-time 1 --measurement-time 1
# 应用 helper 共享改动后，使用相同的 benchmark 输入：
cargo bench -p gpui-rsx-core --bench expansion -- \
  --baseline before09 --sample-size 10 --warm-up-time 1 --measurement-time 1
```

比较两个版本时使用相同的 benchmark 代码，并保留 Criterion 报告目录。发布性能结论前，
应在空闲机器上进行更长时间的测量。

仓库包含 class 解析/codegen 的 benchmark 目标：

```bash
cargo bench --bench class_performance --no-run
```

真实 GPUI 集成使用 demo crate 检查：

```bash
cargo check --manifest-path demo/Cargo.toml --bins --locked
```

文档示例和导航用文档站构建验证：

```bash
cd docs
bun run build
```

## 增量分析实测（2026-11-04）

Apple M3 Pro、Rust 1.99.1 下，Criterion 使用 30 个样本、预热 1 秒、测量 2 秒，
得到以下本地估计值：

| 场景 | 索引和 class 复用优化前 | 优化后 |
| --- | --- | --- |
| 修改 80 个宏中的一个 | 0.21 ms | 0.042 ms |
| 修改 320 个宏中的一个 | 3.03 ms | 0.126 ms |
| 修改 1280 个宏中的一个 | 50.6 ms | 0.507 ms |
| 完整分析 80 个宏 | 1.42 ms | 1.34 ms |
| 增量分析含 50 个宏的 5000 行文件 | 0.133 ms | 0.094 ms |

宏数量测试重复使用较小的静态宏体；5000 行测试包含普通注释行。这些数值只测分析，
不代表编辑器端到端延迟。每次更新先建立索引，将字面量、诊断和 class token 分配给
所属的最内层宏。复用未修改宏体时只复制对应结果并平移字节偏移。同一宏体内复用
class 诊断、分类和颜色；生成的语法对象和 span 不跨请求缓存。

展开基准也覆盖已有的共享 runtime：单个动态调用点的内联 helper 约需 511 µs，
配置共享模块后约 13 µs，字符串化的展开体积从约 47 KB 降至 1.1 KB。共享模块还有
一次性的生成和编译成本，因此这些数值不代表整个应用的构建耗时或运行时帧率。

```bash
cargo bench -p gpui-rsx-tools --bench analysis --no-default-features -- \
  --sample-size 30 --warm-up-time 1 --measurement-time 2
cargo bench -p gpui-rsx-core --bench expansion -- dynamic_class \
  --sample-size 30 --warm-up-time 1 --measurement-time 2
```

## 编辑器与 matcher 实测（2026-10-29）

本机 macOS ARM64 上，包含 50 个宏的 5000 行文件完整分析约 **1.12ms**，修改单个平衡
宏后增量分析约 **0.15ms**。样本由普通注释行与小型 RSX 宏体组成，不代表任意 Rust 文件的
延迟上限。复现：`cargo bench -p gpui-rsx-tools --bench analysis -- 5000_lines`。
宏外或结构性修改会完整扫描；不含 `rsx` 的文件跳过分析，LSP 会合并队列中连续的编辑。
语义高亮分类和颜色缓存在分析结果中，后续请求直接复用。

常用运行时 matcher 改为按首字节分派。10 个短时 stub 样本中，简单动态 class 约
16→14ns，复杂组合约 129→89ns；单独的 `gap-4` 从约 9ns 回退至 11ns，数值回退路径
保持约 13ns。这是小型合成基准，不代表所有输入均提速。复现：
`cargo bench --bench class_performance -- dynamic_`。
