---
title: Getting Started
description: Install GPUI-RSX, configure GPUI Kit, and render your first native desktop view.
---

Build a native counter window. Clicking **Increment** updates the count and redraws the view. To try the syntax without a local Rust toolchain, open the [Playground](/gpui-rsx/playground/).

The [Kit demo](/gpui-rsx/compatibility/) uses Rust 1.100.1 and your platform’s native graphics build dependencies. Rust 1.88 is the minimum for the macro and core alone. The optional CLI requires Rust 1.98.

## 1. Add dependencies

For a new project, run:

```sh
cargo new rsx-counter
cd rsx-counter
```

Add these two entries under the existing `[dependencies]` heading in `Cargo.toml`:

```toml title="Cargo.toml"
gpui = { package = "gpui-kit", version = "=1.0.0" }
gpui-rsx = "0.15.0"
```

The `gpui` alias lets generated code use Kit’s engine, controls, and icons. Do not add a separate GPUI engine. Commit `Cargo.lock` after building.

> Upgrading from Zed Git `gpui` or the official `gpui = "0.2.2"` crate? Follow the [Migration Guide](/gpui-rsx/guides/migration/).

## 2. Write your first view

Replace `src/main.rs` with a complete counter view. Always import `gpui::*` and `gpui::prelude::*` so generated builder methods are in scope:

```rust title="src/main.rs"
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        rsx! {
            <div
                class="size-full flex flex-col gap-[16px] p-[24px]"
                bg={cx.theme().background}
                text_color={cx.theme().foreground}
            >
                <h1 class="text-xl font-bold">{format!("Count: {}", self.count)}</h1>
                <p class="text-sm text-gray-500">
                    {"Static RSX expands directly to native GPUI builder calls."}
                </p>
                <Button("increment")
                    label="Increment"
                    primary
                    onClick={rsx_listener!(cx, notify, |view, _, _, _| {
                        view.count += 1;
                    })}
                />
            </div>
        }
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx: &mut App| {
        gpui::init(cx);
        gpui::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|_| CounterView::default())
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
```

## 3. Run the application

Run this in the directory containing `Cargo.toml`:

```sh
cargo run
```

The window starts at `Count: 0`. Click **Increment** once and check for `Count: 1`. The `notify` argument tells the listener to redraw after changing `view.count`.

:::tip[Running the repository examples]
These commands run from the **GPUI-RSX repository root**, not from `rsx-counter`. See [Runnable Demos](/gpui-rsx/examples/demos/) for the full list.

```sh
cargo +1.100.1 run --manifest-path demo/Cargo.toml --bin starter --locked
cargo +1.100.1 run --manifest-path demo/Cargo.toml --bin incident_console --locked
```
:::

## Where to go next

- [Walk through the counter](/gpui-rsx/examples/counter/) to learn how tags, attributes and keyed rows work.
- [Syntax reference](/gpui-rsx/usage/syntax/) for tags, children and components.
- **[Class Handling](/gpui-rsx/usage/class/)** — static expansion, conditional arrays, state variants, and dynamic limits.
- **[Themes & Design Tokens](/gpui-rsx/guides/theming/)** — share colors, spacing, and typography via `rsx.toml`.
- **[IDs and Keys](/gpui-rsx/usage/ids/)** — how automatic IDs work and when to specify `key` or `id`.
- **[CLI & Editors](/gpui-rsx/guides/tooling/)** — set up VS Code / Zed LSP, formatting, linting, and `cargo rsx dev`.
- **[Incident Console](/gpui-rsx/examples/incident-console/)** — study a modular, multi-pane native desktop application.
