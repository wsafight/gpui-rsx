---
title: Migration Guide
description: Upgrade GPUI-RSX, adopt RSX in existing views, and align GPUI dependencies.
---

Upgrading an existing project? Start with your installed version below. For a new app, use [Getting Started](/gpui-rsx/getting-started/).

- [Replace Zed Git dependencies with GPUI Kit](/gpui-rsx/migration/kit/#zed-git-to-gpui-kit)
- [Change spacing units or migrate component styles](/gpui-rsx/migration/spacing/#spacing-scale-state-variants-and-components)
- [Introduce RSX incrementally](/gpui-rsx/migration/incremental/)
- [Rewrite GPUI builder chains as RSX](/gpui-rsx/migration/builder/)
- [Upgrade from 0.10 through 0.14](/gpui-rsx/migration/history/)
- [Consult earlier Git and crate migrations](/gpui-rsx/migration/legacy/)
- [Check the result](#checklist)

## From 0.15.x to 0.16.0 (unreleased)

Run `cargo rsx lint` after updating. For `rsx/conflicting-attribute`, keep the intended value of each single-value attribute and use either `base` or the native constructor inputs. Earlier versions could silently drop the other expression. See the [attribute rules](/gpui-rsx/reference/api/).

If `[line-height]` and `[spacing]` share a key, check the rendered `leading-*` classes. They now use the dedicated line height. Preview `cargo rsx migrate` only when switching spacing scales; upgrading the crate does not require a scale change.

## From 0.14.x or 0.15.x

### Update the application

Save the current manifest, lockfile, configuration and sources together. Use the [verified dependency pair](/gpui-rsx/compatibility/) and matching [CLI and editor versions](/gpui-rsx/guides/tooling/). Kit 1.1.0 uses official `gpui 0.3.0`. Do not add `gpui-pre` as a second engine.

- If `gpui::*` and `gpui::prelude::*` make a derive ambiguous, write `#[derive(gpui::IntoElement)]`.
- If you renamed `gpui` to `engine`, keep `gpui-path = "::engine"` under `[options]` in `rsx.toml`.
- Static classes and the inline runtime need no changes. To share a runtime across many dynamic classes, invoke `gpui_rsx::rsx_runtime!();` once at the crate root and set `dynamic-runtime = "rsx_runtime"` under `[options]`.

### Verify and roll back

Run in the application directory. `cargo check` refreshes the lockfile. Check that `doctor` reports just one `gpui@0.3.0` identity.

```sh
cargo check
cargo rsx doctor --manifest-path Cargo.toml
cargo rsx lint --json
cargo rsx fmt --check
```

`--write` validates input and output and replaces files individually. Review completed paths before retrying a partial migration: applying a scale conversion twice changes sizes. To roll back, restore all saved files together and reinstall the CLI and editor extension for your previous release.

**Compatibility contract.** No macro syntax changes or new required public AST fields. Existing struct literals remain valid. Public expressions still use `syn 2`; match non-exhaustive enums with `_`. Keep using the core root, `syntax`, `queries` and `analyze_semantics`; hidden codegen paths remain available but are experimental. Diagnostics retain their codes, levels and UTF-8 byte ranges. Lint JSON keeps `ok`, `diagnostics`, one-based character columns and optional `code`/`suggestion`. LSP uses zero-based UTF-16 positions. Hot patching, static preview fidelity and timing measurements remain experimental.

## Checklist

- [ ] The current Kit release is aliased as `gpui` and uses its matching snapshot.
- [ ] Startup uses `gpui::application()`, `gpui::init(cx)` and `gpui::open_window(...)`.
- [ ] `Cargo.lock` is committed for applications.
- [ ] Components are imported through `gpui::component` and share the GPUI instance.
- [ ] New RSX modules import `gpui_rsx::rsx`.
- [ ] Repeated stateful elements have `key={...}` or explicit `id={...}`.
- [ ] The migrated view passes `cargo check`.
- [ ] Interactions still call `cx.notify()` after state changes.
