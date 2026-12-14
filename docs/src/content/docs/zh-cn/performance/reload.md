---
title: 开发重载耗时
description: 测量从检测到修改到重启后首次渲染的时间。重启应用会重置状态。
---

测量从检测到修改到重启后首次渲染的时间。重启应用会重置状态。

## 测量开发重载

在仓库根目录使用 Node.js 22 或更新版本运行构建/重启原型：

```sh
node scripts/dev-reload.mjs --manifest-path demo/Cargo.toml --bin counter --offline --report /tmp/rsx-reload.json
```

脚本每 300 ms 检查 Rust、TOML 与 lockfile 变化，串行构建并在成功后重启应用。
构建失败时保留原应用。重复传入 `--watch PATH` 可替换默认监视目录，
`--toolchain VERSION` 可覆盖默认 Rust 1.100.1。Ctrl-C 退出时关闭应用并写出报告。

Counter 在脚本启动下首次调用 render 时输出 `GPUI_RSX_READY`。报告包含构建耗时
`buildMs`、启动到 render 标记的 `restartMs`、检测到改动至标记的 `editToReadyMs`。
其他 binary 需自行输出标记才能测量就绪时间；轮询等待发生在检测之前。
原型通过重新构建和重启进程生效，应用状态会重置。

2026-11-03 在 macOS arm64 上修改一次 Counter 视图，构建约 1.44 秒，检测到改动至
render 标记约 3.43 秒。该观测有热缓存且并行执行其他验证，不能作为性能承诺或加速对比。
标记不代表 GPU 已呈现帧，也不等于用户实际看到更新的时间。
