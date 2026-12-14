---
title: Troubleshooting
description: Common parser, type, runtime, styling, and dependency issues when using GPUI-RSX.
---

Start with the error reported by Rust or `cargo rsx lint`, then find the matching section below. For dependency failures, check the [verified dependency set](/gpui-rsx/compatibility/) before changing the lockfile.

## Find a symptom

- **[Tag and parser errors](/gpui-rsx/troubleshooting/parser/)**: Check closing tags, child expressions and braces around loop bodies.
- **[Class diagnostics](/gpui-rsx/troubleshooting/classes/)**: Find unknown classes, invalid colors or lengths, and unsupported state styles.
- **[Conditional attributes](/gpui-rsx/troubleshooting/conditions/)**: Check the tuple passed to `when` or `whenSome` and the literal required by `whenClass`.
- **[Missing or unstable IDs](/gpui-rsx/troubleshooting/identity/)**: Identify rows that require a stable `key` or an explicit `id`.
- **[Rust types and ownership](/gpui-rsx/troubleshooting/types/)**: Resolve `IntoElement` bounds, moves out of `self` and incompatible fragment types.
- **[Events and rendering](/gpui-rsx/troubleshooting/runtime/)**: Check redraw notifications, event callbacks and the order of style overrides.
- **[Hot reload](/gpui-rsx/troubleshooting/hot-reload/)**: Check the binary, features and macro name when `dx serve --hot-patch` ignores a change.
- **[Dependency conflicts](/gpui-rsx/troubleshooting/dependencies/)**: Inspect the dependency tree for multiple GPUI versions and check the Rust toolchain.

## Getting Help

When filing an issue, include:

- GPUI-RSX version.
- The resolved GPUI snapshot version and source from `cargo tree -i gpui`.
- Minimal RSX snippet.
- Full compiler error or runtime symptom.
- Whether the issue reproduces in the `demo/` crate.
