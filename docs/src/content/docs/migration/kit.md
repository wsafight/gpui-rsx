---
title: Switching to GPUI Kit
description: Use a single GPUI package for the engine, components and platform integration.
---

Use a single GPUI package for the engine, components and platform integration.

## Zed Git to GPUI Kit

Replace the separate Zed Git `gpui`, `gpui_platform` and Git `gpui-component`
dependencies with Kit, preserving the `gpui` crate name for generated code:

```toml
[dependencies]
gpui = { package = "gpui-kit", version = "=1.1.0" }
gpui-rsx = "0.15.0"
```

Kit 1.1.0 pins `gpui = 0.3.0`. Use `gpui::component` for styled controls and
`gpui::base` for unstyled behavior. Replace `gpui_platform::application()` with
`gpui::application()`, initialize Kit before opening a window, and mount its root:

```rust
gpui::application().with_assets(gpui::assets::Assets).run(|cx| {
    gpui::init(cx);
    gpui::open_window(gpui::WindowOptions::default(), cx, |_, cx| {
        cx.new(|_| MyView)
    }).detach_and_log_err(cx);
});
```

Regenerate and commit the application lockfile after the dependency change. The
repository demo uses Rust 1.100.1; the macro/core MSRV remains Rust 1.88. Check
`cargo xtask check-gpui` and the real demo bins before merging the update. GPUI
Fast is a separate optional backend, outside the current compatibility target.

The `gpui-component` theme preset now emits `cx.theme().colors.<field>`. This
keeps colors such as `list` distinct from Kit settings such as `Theme.list`.
Import `gpui::component::ActiveTheme` when using the preset.

[Check current dependencies](/gpui-rsx/compatibility/)
