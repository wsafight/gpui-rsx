---
title: Macro and editor benchmarks
description: These measurements cover isolated tasks on specific revisions. They do not predict a full application build.
---

These measurements cover isolated tasks on specific revisions. They do not predict a full application build.

## 0.9 development measurements

On macOS ARM64 with Rust 1.99.1, short Criterion runs (10 samples, 1 second warmup
and measurement) produced these slope estimates:

| Workload | Before | After |
| --- | --- | --- |
| Static dashboard macro expansion | 66.8 µs | 66.7 µs |
| One dynamic class attribute | 489 µs | 477 µs |
| Four dynamic class attributes in one invocation | 1.99 ms | 0.495 ms |
| Analyze 80 macros / reuse 79 unchanged bodies | 1.00 ms (full) | 223 µs (reuse) |

These are local microbenchmarks, not whole-project cold build timings. The reuse
estimate had a 95% confidence interval of about 199–268 µs. That earlier incremental implementation scanned the Rust token stream and skipped RSX
parsing only for unchanged bodies; the 0.10 measurements below include confined-body scans.
Dynamic helpers are shared within a macro invocation, while each attribute keeps
its own expression evaluation and unknown-class handler.

```bash
cargo bench -p gpui-rsx-tools --bench analysis --no-default-features -- \
  --sample-size 10 --warm-up-time 1 --measurement-time 1
cargo bench -p gpui-rsx-core --bench expansion -- \
  --save-baseline before09 --sample-size 10 --warm-up-time 1 --measurement-time 1
# After applying the helper-sharing change, using the same benchmark inputs:
cargo bench -p gpui-rsx-core --bench expansion -- \
  --baseline before09 --sample-size 10 --warm-up-time 1 --measurement-time 1
```

Use the same benchmark harness on both revisions and retain Criterion's report
directory when comparing them. Longer runs on an idle machine are appropriate
before making a release performance claim.

The repository includes a benchmark target for class parsing/code generation:

```bash
cargo bench --bench class_performance --no-run
```

For real GPUI integration, check the demo crate:

```bash
cargo check --manifest-path demo/Cargo.toml --bins --locked
```

For documentation examples and navigation, build the docs site:

```bash
cd docs
bun run build
```

## Incremental analysis measurements (2026-11-04)

On an Apple M3 Pro with Rust 1.99.1, Criterion runs with 30 samples, a 1-second
warmup and a 2-second measurement produced these local estimates:

| Workload | Before indexing and class reuse | After |
| --- | --- | --- |
| Edit one of 80 macros | 0.21 ms | 0.042 ms |
| Edit one of 320 macros | 3.03 ms | 0.126 ms |
| Edit one of 1280 macros | 50.6 ms | 0.507 ms |
| Full analysis of 80 macros | 1.42 ms | 1.34 ms |
| Edit a 5000-line file with 50 macros | 0.133 ms | 0.094 ms |

The macro-count fixtures repeat small static bodies. The 5000-line fixture includes
ordinary comment lines; these are analysis timings, not end-to-end editor latency.
An index assigns literals, diagnostics and class tokens to their innermost macro once
per update. Reusing an unchanged body then copies only its own results and shifts byte
offsets. Class diagnostic, classification and color results are shared within one body;
generated syntax and spans are not cached across requests.

The expansion benchmark also covers the existing shared runtime: a single dynamic
call site took about 511 µs with an inline helper versus 13 µs when configured to use
the shared module. Its stringified expansion was about 47 KB versus 1.1 KB. The
shared module has a separate one-time generation and compilation cost, so these
numbers do not describe the whole application's build time or runtime frame rate.

```bash
cargo bench -p gpui-rsx-tools --bench analysis --no-default-features -- \
  --sample-size 30 --warm-up-time 1 --measurement-time 2
cargo bench -p gpui-rsx-core --bench expansion -- dynamic_class \
  --sample-size 30 --warm-up-time 1 --measurement-time 2
```

## Editor and matcher measurements (2026-10-29)

On this macOS ARM64 machine, a 5000-line file with 50 macros took about **1.12ms** for
full analysis and **0.15ms** when editing one balanced macro. The fixture includes ordinary
comment lines and small RSX bodies; it is not a bound on arbitrary Rust files. Reproduce with
`cargo bench -p gpui-rsx-tools --bench analysis -- 5000_lines`. Edits outside a balanced
macro use a full scan; files without `rsx` skip analysis, and the LSP coalesces queued edits.
Class classifications and colors are cached for semantic-token and color requests.

The common runtime matcher now dispatches by first byte. A short 10-sample stub benchmark
showed `dynamic_class_simple` at about 16→14ns and `dynamic_class_complex` at 129→89ns;
`gap-4` alone regressed from about 9→11ns and numeric fallback stayed near 13ns. These are
small synthetic workloads, not a uniform speedup guarantee. Reproduce with
`cargo bench --bench class_performance -- dynamic_`.
