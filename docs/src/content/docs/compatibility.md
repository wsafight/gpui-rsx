---
title: Compatibility
description: Verified GPUI Kit, gpui-pre, gpui-component, Rust toolchain, and custom alias compatibility details.
---

GPUI-RSX's primary verified target is **GPUI Kit** and its exact `gpui-pre` snapshot (published by Longbridge with independent version numbers from the official `gpui` crate).

The macro and core crates have no GPUI runtime dependency. Aliasing `gpui-kit` as `gpui` keeps generated `gpui::` paths and GPUI derives aligned automatically.

<!-- gpui-rsx:compat:start -->
### Verified Compatibility

| GPUI-RSX | GPUI Kit | GPUI snapshot | Component |
| --- | --- | --- | --- |
| `0.14.0` | `0.13.0` | `gpui-pre@0.3.16` | `gpui-component@0.13.0` |

This matrix comes from demo/Cargo.lock. Kit supplies GPUI, components and assets; the Cargo alias below preserves the gpui:: path used by RSX expansions. Commit the application lockfile.

```toml
[dependencies]
gpui = { package = "gpui-kit", version = "=0.13.0" }
gpui-rsx = "0.14.0"
```
<!-- gpui-rsx:compat:end -->

### Rust Version for Applications

GPUI Kit 0.13.0 requires **Rust 1.100 or newer**. Its `gpui-pre` 0.3.16 snapshot calls `str::trim_prefix`, which became stable in Rust 1.100. `gpui-pre` does not declare `rust-version`, so an older compiler fails inside `gpui-pre-macros` with `E0658` instead of reporting the minimum version. The `gpui-rsx` crate itself still supports Rust 1.88.

## Verification Scope

| Target | How it is validated | Coverage |
| --- | --- | --- |
| **Pinned Kit snapshot** (above) | Generated API contract, demo builds, tests, and doctests on Linux & macOS CI | Full mapped GPUI method surface and documented Kit integration |
| **Renamed Kit dependency** | Dedicated demo CI fixture without a `gpui` crate alias | Configured `gpui-path`, components, IDs, fragments, inline dynamic classes, and shared runtimes |
| **Official `gpui = "=0.2.2"`** | Dedicated macOS fixture sharing core regression cases | Keys, component defaults, fragments, events, identity, and state updates (not the full API surface) |
| **Other versions or backends** | Not covered by this matrix | Validate your dependency graph, generated code, and runtime behavior before adopting |

:::note[No runtime dependency ≠ universal compatibility]
Having no GPUI runtime dependency in the macro crate does not guarantee compatibility with every GPUI release. Keep the default `gpui` alias (or configure `gpui-path`), import required traits, and use matching component constructors. Remember that `doctor` and `check-gpui` verify the resolved dependency graph—they do not type-check RSX or replace application tests.
:::

When diagnosing an unverified combination, establish a working baseline with the pinned matrix first, then change one dependency at a time.

## Existing dependency aliases

Prefer `gpui = { package = "gpui-kit", ... }`. If your crate already names the dependency something else (for example, `engine`), you have two options:

### Option A: Crate-root alias

```toml title="Cargo.toml"
[dependencies]
engine = { package = "gpui-kit", version = "=0.13.0" }
```

```rust title="src/main.rs"
extern crate engine as gpui;
```

With the default configuration, every binary, example, or integration-test target that uses RSX needs that alias in its own crate root.

### Option B: Configure `gpui-path` in `rsx.toml`

```toml title="rsx.toml"
[options]
gpui-path = "::engine"
```

- Covers generated paths in markup, components, automatic IDs, dynamic keys, `rsx_listener!`, `rsx_update!`, and `rsx_runtime!()`.
- Supports crate-root re-exports such as `crate::ui` (each target must expose that re-export).
- Paths cannot contain generic arguments or start with `self` or `super`.
- An explicit `rsx_runtime!(::other_engine)` overrides this setting.
- With a custom `gpui-path`, `#[component]` functions implement `IntoElement` via `ViewElement`, so GPUI 0.2.x (which uses `Component`) supports `#[component]` functions only under the default `gpui` crate name.

:::tip[Track `rsx.toml` creation automatically]
Existing `rsx.toml` files are tracked during macro expansion. To detect a newly created `rsx.toml` without editing Rust source files, add this to your crate's `build.rs`:

```rust title="build.rs"
fn main() {
    println!("cargo:rerun-if-changed=rsx.toml");
}
```

If the tracked file is absent, Cargo re-runs the build script; keep an empty `rsx.toml` if you want to disable configuration without repeated rebuilds.
:::

User expressions, explicit prop types, and GPUI's own derive macros still follow their own imports (for instance, `#[derive(engine::IntoElement)]` may still reference `gpui::`). Verify the renamed-dependency fixture locally with:

```bash
cargo +1.100.1 test --manifest-path tests/fixtures/gpui-renamed/Cargo.toml --target-dir demo/target
```

## Current Demo Matrix

| Item | Value |
| --- | --- |
| Rendering backend | Kit's default `gpui-pre` from crates.io |
| GPUI-RSX root crate MSRV | `1.88.0` |
| Demo Rust toolchain | `1.100.1` |
| Demo check command | `cargo +1.100.1 check --manifest-path demo/Cargo.toml --bins --locked` |

The root crate MSRV and demo toolchain are managed separately—developing the macro itself does not require GPUI platform libraries.

## Published GPUI 0.2.2 Regression Checks

A dedicated macOS fixture verifies dynamic string keys, numeric component defaults, mixed root fragments, listener signatures, element identity, and explicit state updates against `gpui = "=0.2.2"` (with `font-kit`, `runtime_shaders`, `test-support`, and `tailwind-scale`):

```bash
cargo test --manifest-path tests/fixtures/gpui-0.2.2/Cargo.toml
```

## Share One GPUI Type Identity

Use Kit's unified re-exports through `gpui::component`, `gpui::base`, and `gpui::platform`:

- Call `gpui::init(cx)` before opening windows.
- Mount roots with `gpui::open_window(...)`.
- Load icons via `application().with_assets(gpui::assets::Assets)`.

Do not mix direct Zed Git `gpui`, `gpui_platform`, or standalone Git component dependencies alongside GPUI Kit—each crate instance defines distinct Rust types that cannot be interchanged.

Verify your dependency tree has a single engine instance:

```bash
cargo xtask check-gpui
cargo tree --manifest-path demo/Cargo.toml --locked -i gpui-pre
```

## Keeping Versions in Sync

Follow GPUI Kit's stable releases. The compatibility workflow tracks the latest non-yanked Kit release on crates.io, updates the demo pin, and regenerates the lockfile, API tables, snapshots, specification, and this matrix. GPUI Fast is optional; the verified matrix covers Kit's default `gpui-pre` backend.
