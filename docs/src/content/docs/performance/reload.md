---
title: Development reload times
description: Measure the time from a detected edit to the first render after a restart. The application loses its state on restart.
---

Measure the time from a detected edit to the first render after a restart. The application loses its state on restart.

## Measure development reloads

From the repository root, run the build/restart prototype with Node.js 22 or newer:

```sh
node scripts/dev-reload.mjs --manifest-path demo/Cargo.toml --bin counter --offline --report /tmp/rsx-reload.json
```

It polls Rust, TOML and lockfiles every 300 ms, serializes builds and restarts after
success. A failed build leaves the previous application running. Use repeated
`--watch PATH` arguments to replace the default source roots, and `--toolchain VERSION`
to override Rust 1.100.1. Stop with Ctrl-C to close the application and write the report.

The Counter emits `GPUI_RSX_READY` at its first render invocation when launched by
the script. Report fields are build duration (`buildMs`), launch to render marker
(`restartMs`) and change detection to marker (`editToReadyMs`). Other binaries need
their own marker to measure readiness. Polling time precedes change detection.
This prototype rebuilds and restarts the process; application state is reset.

On 2026-11-03, one Counter view edit took about 1.44 s to build and 3.43 s from
detection to the render marker on macOS arm64. Those are warm-cache observations
with concurrent validation, not a performance guarantee or a speedup comparison.
The marker does not measure GPU presentation or the time the user sees the frame.
