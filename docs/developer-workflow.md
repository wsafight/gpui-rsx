# 开发流程检查

这份记录对应工作流与回归保障的开发改动。宏生成 API 的完整适配目标继续使用
demo 锁定的 Kit 1.0.0 / GPUI 0.3.0；独立热更新夹具验证同一版本的热补丁接入路径。

Kit 的默认 feature 仍名为 `gpui-pre`，但 API 契约跟随引擎直接依赖的 `gpui-macros`，
不使用 Kit 为兼容重导出保留的 `gpui-pre-macros`。五组 trait 的方法与签名不变，
只有 8 个样式模板改用 `::gpui::`。原生 `driver` 示例依赖桌面会话，不能稳定断言
虚拟列表状态，因此继续用 `test-support` 验证点击、焦点和列表，不引入生产依赖。

公开 AST 暴露 `syn 2` 表达式。为避免调用方混用两代不兼容的类型，保留 `syn 2` 和
`prettyplease 0.2`。SWC 仅供 `convert` 使用。文档站的 `svgo` 和 `css-select` 仍要求
`css-what 7`，待两者都支持 8 后再移除 `8.1.0` 覆盖并复查锁文件。

## 按改动运行 CI

`.github/scripts/ci-changes.cjs` 根据 PR 相对基准分支的文件差异选择检查。文档改动运行
文档与 Playground 检查；core 改动还验证原生 demo、工具和编辑器。未知路径采用完整
检查，main、每周定期和手动运行也执行完整检查。

Playground WASM 只构建一次，worker 测试通过后上传为 `playground-wasm`，供文档构建
下载。`docs.yml` 由 CI 调用，PR 只构建与测试，main 推送才部署 Pages。
`Required Checks` 汇总成功、跳过和失败状态；分类失败、任务失败或取消会使它失败。

```sh
node --test .github/scripts/*.test.cjs scripts/test-hot-reload.test.mjs scripts/test-readme.test.mjs scripts/measure-native.test.mjs
```

## 文档和原生界面回归

```sh
bun install --cwd docs --frozen-lockfile
bunx --cwd docs playwright install chromium
bun run --cwd docs build
bun run --cwd docs test:browser
cargo +1.100.1 test --manifest-path demo/Cargo.toml --bin incident_console --test native_controls --all-features --locked
```

浏览器检查覆盖中英文、明暗主题、375px 与 1280px 视口、导航、表格滚动、诊断定位和
分享恢复。首页截图、失败截图和 trace 保留为 CI 产物；当前没有像素差异基准。
测试使用独立预览端口，并绕过 Astro 的后台预览锁，便于与日常预览并行。
本地已有兼容 Chromium 时，可设置 `RSX_CHROMIUM_EXECUTABLE` 指定二进制。

控制台测试实际挂载 Kit 窗口并派发点击，检查筛选、详情页签、条目完成后的选择协调、
空队列恢复，以及 1千、1万、10万条数据的虚拟滚动和选择保持。
`demo/tests/native_controls.rs` 另行检查 Kit 输入框的 Unicode 输入、组合字符退格、
全选替换，以及多次界面更新后的文本、焦点和单次点击回调。退格断言遵循 Kit 当前
逐个删除组合标记的行为，不假定按完整字素簇删除。这些是无头窗口中的输入事件，
不覆盖操作系统输入法、物理键盘或实际屏幕呈现。`test_support` 在正式构建中保留
原生元素类型，不额外插入布局节点。
README 的首个示例来自 `demo/src/bin/starter.rs`，CI 同时编译该二进制并检查双语文本
与源码一致。文本一致性检查每次都运行，单独修改 README 也能发现示例偏差。

## 边界与失败路径回归

```sh
cargo test -p gpui-rsx-tools --no-default-features --lib --tests
cargo test -p cargo-rsx --test recovery
```

- 宏发现覆盖导入别名、作用域、原始标识符、字符串与嵌套注释恢复，以及恢复预算耗尽。
  Unicode 文档按每个 UTF-8 边界逐步输入和删除，逐步对比增量分析与全量分析的结果。
- 同名 `macro_rules!` 的测试覆盖定义前后、嵌套块和模块、递归调用、Unicode 与原始
  标识符，以及增量添加、删除与恢复。CLI 写入前后逐字节对比自定义宏源码；LSP
  检查遮蔽后的诊断清除、空格式化结果和解除遮蔽后的悬停恢复。
- CLI 在不完整源码中允许只读预览，但拒绝格式化与迁移写入；同项目内完好的文件也
  必须保持原样。真实 LSP 消息验证中文与 emoji 后的 UTF-16 定位、增量修复、诊断清除
  和别名模式切换。
- 控制台将全部筛选与排序组合对照不使用缓存的结果，并在连续修改后检查旧快照不变、
  ID 索引和选择一致。无头窗口实际点击 10万条数据的末行，再切换数据量、清空与恢复。
- 可选采样器的测试随 `--all-features` 运行，验证 10 帧预热、60 帧采样、回调去重、
  分位数、基线扣除、计数下溢和写入失败。
- 两个原生验证脚本覆盖分块 UTF-8 日志、不完整 render 行、陈旧报告、进程提前退出、
  超时与信号清理。热补丁成功还要求 PID 和状态连续，不能只匹配到新的版本文字。

## 热补丁验证

```sh
cargo run -p cargo-rsx -- doctor --manifest-path tests/fixtures/hot-reload/Cargo.toml --features hotreload,kit --hot-reload --json
node scripts/test-hot-reload.mjs
```

脚本要求可用的桌面会话和 Dioxus CLI 0.7.10；`RSX_DX` 可指定独立安装的二进制。
它修改临时副本，在原生 render 回调中检查 revision、PID 和状态，结束后停止进程。
报告记录源码写入到观察到 render 日志的耗时及轮询间隔，不代表屏幕呈现延迟。
构建失败、进程退出、超时清理和失败记录保留另有测试。2026-11-08 的可见窗口验证中，
修改版本文字和面板颜色后 PID 不变，秒数从 27 继续到 35，点击数保留为 26。
脚本本身不派发点击，也不做像素差异比较。步骤、结果和限制见
[热更新夹具说明](../tests/fixtures/hot-reload/README.md)。

## 性能基准

CI 的宏展开与编辑器分析门禁分别使用 10% 和 20% 阈值，首次失败会重测两端。
分析覆盖 80/320/1280 个宏的增量更新和 5000 行文档。它们测量库内操作，不能替代
真实应用的编译测量。

### 0.15.0 对照记录

2026-12-14，[Linux 测量日志](https://github.com/wsafight/gpui-rsx/actions/runs/49321985398/job/151767965670)
对比 `4a34c9a` 和 `5617253`。Ubuntu 24.04、Rust 1.99.1、锁定依赖，基准和候选使用
同一台运行器与同一份 Criterion 用例。采样 30 次，预热 1 秒，测量 2 秒。
5000 行中每 100 行有一个宏；全量分析耗时下降 10.94%。下表负数表示耗时下降。

| 编辑位置 | 增量耗时变化 | 置信下界 | 新版前后缀扫描 | 宏边界复用 | 变更体诊断 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 头 | -66.35% | -66.52% | 3.80 µs | 2.78 µs | 4.30 µs |
| 中 | -62.81% | -62.90% | 3.66 µs | 2.71 µs | 4.17 µs |
| 尾 | -58.89% | -59.03% | 3.49 µs | 2.75 µs | 4.36 µs |

后三列分别测量独立步骤，不含整个文档的导入检查、复用索引构建与结果装配，不能相加
当作总延迟。用下列命令复跑。`RSX_BASE_CLI` 指向另行构建的旧版 release 二进制；
省略时只测当前版本。CLI 与 LSP 结果、逐次延迟、输出快照保存在 `target/measure-tools-*/`。

```sh
cargo bench --locked -p gpui-rsx-tools --bench analysis -- 5000_lines --sample-size 30 --warm-up-time 1 --measurement-time 2
cargo test --release --locked -p gpui-rsx-tools --lib edit_stages -- --ignored --nocapture
cargo build --release --locked -p cargo-rsx
RSX_BASE_CLI=/path/to/0.14.1/cargo-rsx CARGO_NET_OFFLINE=true node scripts/measure-tools.mjs
```

macOS arm64、Apple M3 Pro、Rust 1.99.1、Node 24.5.0，`cargo-rsx` 0.14.1 → 0.15.0。
两版各预热一次，之后交替运行 5 轮，记录中位数。所有 CLI 标准输出逐字节相同。
测量包含进程启动和配置发现，不含 `--write` 的临时文件与同步开销。

| 输入 | lint | fmt | migrate |
| --- | ---: | ---: | ---: |
| 2 行 | 104.22 → 112.30 ms | 2.57 → 2.73 ms | 85.03 → 83.35 ms |
| 12000 行 | 318.13 → 282.16 ms | 419.63 → 258.11 ms | 231.96 → 234.30 ms |

同机 LSP 每隔约 3 ms 发一次编辑，共 50 次。大文件 1,008,890 字节，含嵌套宏、中文、
非 BMP 字符和 CRLF。每次更新分析对应一次诊断发布，不计首次打开及最后的全量校验。
每轮断言版本递增，最终诊断与单独全量打开完全相同。

| 输入 | 打开 ms | 更新分析次数 | 末次延迟 ms | 已发布版本 p50 / p95 ms | 峰值 RSS 字节 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2 行 | 224.79 → 204.49 | 50 → 3 | 0.47 → 9.72 | 0.09 / 0.17 → 3.63 / 9.72 | 76,578,816 → 74,891,264 |
| 12000 行 | 332.23 → 320.74 | 27 → 3 | 7.88 → 16.13 | 7.48 / 8.41 → 9.01 / 16.13 | 105,103,360 → 105,332,736 |

合并编辑减少了重复分析，也给最后一次输入增加了最多约 8 ms 的空闲等待。持续输入时
按 60 ms 时间窗或消息上限刷新，保存和请求会提前刷新。分位数只含实际发布的版本，
新版仅 3 个样本，不能当成稳定的延迟分布。LSP 原始结果来自 `measure-tools-9CTQdK`
和 `measure-tools-7VHx9j`，候选代码 `45e111c`；CLI 多轮复测目录为 `measure-tools-n4IY0V`。

同一组实验还用 stub 编译 1 和 32 个调用点。表内字节数为一次 `rsx_expand!` 文本长度
乘以调用次数，不计一次性的共享 helper，也不代表机器码体积。静态输出仅临时目录名不同；
动态输出增加了调试去重上限（每处最多记录 256 个、每个不超过 256 字节的未知类名）。

| 模式 | 单处字节 | 32 处字节 | 32 处热构建 ms |
| --- | ---: | ---: | ---: |
| 静态 | 162 → 162 | 5,184 → 5,184 | 198 → 222 |
| 内联动态 | 66,074 → 66,176 | 2,114,368 → 2,117,632 | 2,971 → 2,909 |
| 共享动态 | 1,800 → 1,898 | 57,600 → 60,736 | 405 → 395 |

这些构建只跑一轮，本机同时有其他构建，不能据此判断跨版本编译速度。多个动态调用点
可按[迁移说明](src/content/docs/zh-cn/guides/migration.md)启用共享运行时；默认仍内联。

### 原生 starter 构建

```sh
node scripts/measure-builds.mjs
```

脚本使用 demo 的 Rust 工具链、Cargo.lock 与最小原生应用，在新 target 中依次构建、
重复构建并修改视图后重建。registry 依赖需事先缓存。每次运行创建独立目录，保留
三个 timing HTML、日志和 JSON；不会删除用户的构建缓存。比较结果时应保持环境一致，
也不要与其他构建并行运行。

2026-12-14，[同一台 Ubuntu 24.04 运行器](https://github.com/wsafight/gpui-rsx/actions/runs/49322878742/job/151770704124)
用 Rust 1.100.1 先后构建 `4a34c9a` 和 `9e7f962`。两端均使用各自锁文件、同一份测量脚本和
独立空 target。构建不含下载，体积为带调试信息的可执行文件，不能推算发布包大小。

| starter | 冷构建 | 无改动 | 修改视图 | 二进制字节 |
| --- | ---: | ---: | ---: | ---: |
| 0.14.1，Kit 0.13 | 170.429 s | 0.377 s | 2.992 s | 793,501,760 |
| 0.15.0，Kit 1.0 | 175.104 s | 0.482 s | 2.861 s | 810,688,232 |

这一轮冷构建耗时增加 2.7%，无改动多 105 ms，视图重建少 131 ms，二进制增大 2.2%。
结果覆盖依赖和 RSX 的合并变化，单次测量不能归因到某一个包。可在 GitHub Actions 的
`Release preflight` 手动复跑，下载 `starter-timings` 原始记录。另一个独立任务运行
`scripts/check.sh --release`，只模拟四个 crate 的发布，不上传包。

2026-11-08，在本机 macOS arm64、Rust 1.98.1 上运行一次，Kit 0.8.1 的 starter 得到：

| 场景 | 耗时 |
| --- | --- |
| 空 target 首次构建 | 69.882 秒 |
| 无改动再次构建 | 0.767 秒 |
| 视图文字 Count 改为 Total 后重建 | 1.335 秒 |

运行时没有其他 Cargo 构建，热更新演示窗口保持运行。依赖源码已缓存；这里的首次构建
不含下载。测量使用本分支提交前的工作区，只运行一轮，没有与 main 做对照，不能据此
声称构建提速。原始结果保存在本地 `target/build-baselines/measurement-DpMOEs/`，
包含每阶段的 Cargo timing HTML、日志与 `results.json`；这些产物不提交到仓库。

## 原生大数据采样

```sh
node scripts/measure-native.mjs
node scripts/measure-native.mjs --release
```

脚本使用 Kit 0.9.0、Rust 1.98.1 和真实窗口，依次采样 1千、1万、10万条数据。
每组先预热 10 帧，再记录 60 帧滚动和选择。过滤、排序及首次数据加载不在这段
稳态采样内。运行时保持窗口可见；缺少呈现样本会使验证失败，而不是当作零耗时。
原始数据和日志保存在 `target/native-baselines/`。这些 CPU 侧数据不包含 GPU 完成、
屏幕扫描、真实输入延迟、分配次数或内存占用，不能换算成承诺的 FPS。

2026-11-08，在 Apple M3 Pro、macOS Darwin 25.6.0 上进行 debug 采样，结果如下：

| 数据量 | CPU draw p95 | 呈现间隔 p95 | 每帧最多构建行数 |
| --- | --- | --- | --- |
| 1千条 | 12.952 ms | 17.269 ms | 10 |
| 1万条 | 13.763 ms | 18.104 ms | 10 |
| 10万条 | 14.909 ms | 18.858 ms | 10 |

每组均取得 60 个呈现样本。原始结果在本地
`target/native-baselines/2026-11-08T07-01-14.045Z/`。测量时没有其他 Cargo 构建，
但桌面仍有其他应用运行；这是单轮观测，不是与 main 的受控对照。此前一次采样中，
10万条窗口没有呈现间隔样本，脚本正确拒绝了该轮结果；失败数据仍保留在本地。

同日的分析基准冒烟测试使用 10 个样本、1 秒预热和 1 秒测量。80 个宏的全量分析约
1.282 ms，单宏编辑约 41.8 µs，1280 个宏的增量更新约 509.3 µs。5000 行文档的
增量更新约 103.5 µs，比既有本机基准慢约 7%，未超过 20% 门禁；不能据此声称分析
全面提速。别名作用域和不完整源码恢复以正确性为先，包含宏别名或 `macro_rules!`
定义的文档暂时重新发现整份文件的宏，再复用未变宏体的分析结果。
