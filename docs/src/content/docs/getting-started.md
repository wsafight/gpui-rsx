---
title: Getting Started
description: Install GPUI-RSX, configure GPUI Kit, and render your first native desktop view.
---

Get from zero to a running native GPUI window in a few minutes. **GPUI-RSX** expands JSX-like markup into plain GPUI builder calls at compile time—there is no virtual DOM and no runtime template parser.

:::caution[Two things to know up front]
1. **HTML-like tags are GPUI containers:** `div`, `span`, `button`, `input`, and `form` all expand to GPUI `div()`. They do not add browser form or keyboard semantics. For interactive native controls, use component builders such as `<Button("save") label="Save" primary />` (see [Components](/gpui-rsx/usage/syntax/#components)).
2. **Pixel spacing by default:** `p-4` and `gap-4` mean `4px`. If you prefer Tailwind's 4px scale (`gap-4` → `16px`), use `rsx_tw!` or enable it crate-wide in [`rsx.toml`](/gpui-rsx/guides/theming/).
:::

## 1. Add dependencies

Add **GPUI Kit** (aliased as `gpui` so macro-generated paths resolve cleanly) and **GPUI-RSX** to your `Cargo.toml`:

```toml title="Cargo.toml"
[dependencies]
gpui = { package = "gpui-kit", version = "=0.10.0" }
gpui-rsx = "0.13.0"
```

GPUI Kit pins its matching `gpui-pre` snapshot and re-exports the engine, `gpui-component` controls, and icons. Commit `Cargo.lock` so builds stay reproducible across machines.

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
        .expect("failed to open window");
        cx.activate(true);
    });
}
```

## 3. Run the application

Launch from your project root:

```sh
cargo run
```

GPUI requires your platform's native build dependencies. Check the [Compatibility Matrix](/gpui-rsx/compatibility/) to align Rust, GPUI Kit, and component versions.

:::tip[Want to try a working app immediately?]
From a checkout of this repository, run any of the ten [Runnable Demos](/gpui-rsx/examples/demos/):

```sh
cargo run --manifest-path demo/Cargo.toml --bin starter --locked
cargo run --manifest-path demo/Cargo.toml --bin incident_console --locked
```
:::

## Core mental model

Once your first window opens, four patterns cover 90% of day-to-day RSX code:

### Elements & text children

Every element expands into a GPUI builder chain. Mix string literals and Rust expressions freely inside tags:

```rust
rsx! {
    <div>
        "Count: "
        {self.count.to_string()}
    </div>
}
// Expands to:
// div().child("Count: ").child(self.count.to_string())
```

### Flags, value attributes & aliases

| RSX syntax | Expands to | When to use |
| --- | --- | --- |
| `<div flex flex_col rounded_md />` | `.flex().flex_col().rounded_md()` | Zero-argument builder flags |
| `<div gap={px(16.0)} bg={rgb(0x3b82f6)} />` | `.gap(px(16.0)).bg(rgb(0x3b82f6))` | Typed Rust values & theme colors |
| `<button onClick={handler} textColor={rgb(0xffffff)} />` | `.on_click(handler).text_color(...)` | CamelCase aliases for GPUI snake_case methods |

### Static & conditional `class`

String literals and `clsx`-style conditional arrays expand **entirely at compile time** with zero runtime parsing:

```rust
rsx! {
    <div
        class={[
            "flex items-center p-8 rounded-md",
            if selected { "bg-blue-500 text-white" } else { "bg-gray-100" },
            disabled && "opacity-50",
        ]}
        w={px(self.sidebar_width)}
        bg={cx.theme().background}
    >
        {label.as_str()}
    </div>
}
```

If a class string is assembled at runtime (`class={row_class}`), GPUI-RSX generates a compact `StyleRefinement` matcher. Dynamic strings do not support state variants (`hover:`, `active:`) or stateful scroll classes—see [Class Handling](/gpui-rsx/usage/class/) for the full matrix.

### Interactive controls & keyed lists

- **Components:** Pass constructor arguments in parentheses (`<Button("save") ... />` → `Button::new("save")`).
- **Events:** Wrap updates in `rsx_listener!(cx, notify, |view, _, _, _| { ... })` to mutate state and trigger a redraw automatically, or pass `cx.listener(...)` directly.
- **Lists:** Add `key={...}` to interactive elements inside `{for ...}` so GPUI preserves element identity across updates. For uniform-height lists with hundreds or thousands of rows, switch to `<uniform_list>`.

```rust
rsx! {
    <ul>
        {for task in &self.tasks {
            <li key={task.id} onClick={handler}>
                {task.title.as_str()}
            </li>
        }}
    </ul>
}
```

## Where to go next

- **[Syntax Reference](/gpui-rsx/usage/syntax/)** — elements, fragments, loops, `#[component]`, and named slots.
- **[Class Handling](/gpui-rsx/usage/class/)** — static expansion, conditional arrays, state variants, and dynamic limits.
- **[Themes & Design Tokens](/gpui-rsx/guides/theming/)** — share colors, spacing, and typography via `rsx.toml`.
- **[IDs and Keys](/gpui-rsx/usage/ids/)** — how automatic IDs work and when to specify `key` or `id`.
- **[CLI & Editors](/gpui-rsx/guides/tooling/)** — set up VS Code / Zed LSP, formatting, linting, and `cargo rsx dev`.
- **[Incident Console](/gpui-rsx/examples/incident-console/)** — study a modular, multi-pane native desktop application.
