# GPUI-RSX

English | [简体中文](./README_CN.md)

[![CI](https://github.com/wsafight/gpui-rsx/actions/workflows/ci.yml/badge.svg)](https://github.com/wsafight/gpui-rsx/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/wsafight/gpui-rsx/branch/main/graph/badge.svg)](https://codecov.io/gh/wsafight/gpui-rsx)
[![Crates.io](https://img.shields.io/crates/v/gpui-rsx.svg)](https://crates.io/crates/gpui-rsx)
[![Documentation](https://docs.rs/gpui-rsx/badge.svg)](https://docs.rs/gpui-rsx)

Build native GPUI desktop views with RSX tags and Rust expressions. The macro compiles tags into GPUI calls that work alongside your existing Rust components.

[Get started](https://wsafight.github.io/gpui-rsx/getting-started/) · [Playground](https://wsafight.github.io/gpui-rsx/playground/) · [Documentation](https://wsafight.github.io/gpui-rsx/) · [API reference](https://wsafight.github.io/gpui-rsx/reference/api/)

```rust
rsx! {
    <div class="flex flex-col gap-8 p-16">
        <h1 class="text-xl font-bold">{project.name.clone()}</h1>
        <p>{format!("{} tasks", project.tasks.len())}</p>
    </div>
}
```

The [Incident Console](https://wsafight.github.io/gpui-rsx/examples/incident-console/) uses a virtual list for 100,000 sample incidents. See the [task list, project dashboard and native controls](https://wsafight.github.io/gpui-rsx/#native-apps) for smaller examples.

<a href="https://wsafight.github.io/gpui-rsx/examples/incident-console/"><img src="./docs/public/incident-console.webp" width="640" alt="Incident Console showing filters, the queue and service metrics"></a>

## Run the demo

Install the [native dependencies](./demo/README.md) and run the counter from the repository root. Click `Increment` to update the count.

```sh
cargo +1.100.1 run --manifest-path demo/Cargo.toml --bin starter --locked
```

## Add to your project

Add these dependencies to `Cargo.toml`. Already using GPUI? [Migrate one view at a time](https://wsafight.github.io/gpui-rsx/migration/incremental/).

<!-- gpui-rsx:compat:start -->
### Verified Compatibility

| GPUI-RSX | GPUI Kit | GPUI snapshot | Component |
| --- | --- | --- | --- |
| `0.15.0` | `1.0.0` | `gpui@0.3.0` | `gpui-component@1.0.0` |

This matrix comes from demo/Cargo.lock. Kit supplies GPUI, components and assets; the Cargo alias below preserves the gpui:: path used by RSX expansions. Commit the application lockfile.

```toml
[dependencies]
gpui = { package = "gpui-kit", version = "=1.0.0" }
gpui-rsx = "0.15.0"
```
<!-- gpui-rsx:compat:end -->

<details>
<summary>Show the complete counter (src/main.rs)</summary>

```rust
use gpui::component::{
    ActiveTheme as _,
    button::{Button, ButtonVariants as _},
};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::{rsx, rsx_listener};

#[derive(Default)]
struct CounterView {
    count: usize,
}

impl Render for CounterView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        rsx! {
            <div class="size-full flex flex-col gap-[16px] p-[24px]"
                bg={cx.theme().background} text_color={cx.theme().foreground}>
                <h1>{format!("Count: {}", self.count)}</h1>
                <Button("increment") label="Increment" primary
                    onClick={rsx_listener!(cx, notify, |view, _, _, _| {
                        view.count += 1;
                    })} />
            </div>
        }
    }
}

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            gpui::init(cx);
            gpui::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| CounterView::default())
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
```

</details>

## Working with RSX

- **Controls:** `<button>` is a container. Use [native components](https://wsafight.github.io/gpui-rsx/usage/components/) such as `<Button("save")>` for button behavior.
- **Spacing:** `gap-4` means 4px by default and 16px with `rsx_tw!`. See [spacing scales](https://wsafight.github.io/gpui-rsx/usage/utilities/).
- **Styling:** Static classes expand at compile time. Strings assembled at runtime need parsing. [Compare class forms](https://wsafight.github.io/gpui-rsx/usage/class/).
- **Editors:** Install [`cargo-rsx`](https://wsafight.github.io/gpui-rsx/guides/tooling/) for completions, diagnostics and quick fixes in [VS Code and Zed](https://wsafight.github.io/gpui-rsx/tooling/editors/).

---

[Changelog](./CHANGELOG.md) · [Architecture](./ARCHITECTURE.md) · [Contributing](./CONTRIBUTING.md) · [MIT License](./LICENSE)
