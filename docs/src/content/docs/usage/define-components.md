---
title: Defining components
description: Apply `#[component]` to a synchronous function or a named-field struct to generate a typed builder.
---

Apply `#[component]` to a synchronous function or a named-field struct to generate a typed builder.

## Function components

Use `#[component]` on a synchronous function to generate the same props builder as a
struct component. The function runs during GPUI rendering:

```rust
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::{component, rsx};

#[component]
fn Badge(
    label: SharedString,
    #[prop(default)] highlighted: bool,
    #[prop(default = 2)] depth: u8,
    #[children] children: Vec<AnyElement>,
    #[context] cx: &mut App,
) -> impl IntoElement {
    let _ = (cx, depth);
    rsx! {
        <div class="flex gap-2" whenClass={(highlighted, "bg-blue-500")}>
            {label}{...children}
        </div>
    }
}

let badge = rsx! {
    <Badge label="Inbox" highlighted>
        <><span>{"3 unread"}</span><span>{"!"}</span></>
    </Badge>
};
```

| Annotation | Purpose | Accepted types / notes |
| --- | --- | --- |
| Plain parameter | Required prop | Any owned type or `'static` reference; missing props fail at compile time |
| `#[prop(default)]` / `#[prop(default = expr)]` | Optional prop | `bool` props gain flag (`highlighted`) and conditional (`highlightedIf={cond}`) setters |
| `#[prop(callback)]` | Closure prop | `Rc<dyn Fn...>` or `Box<dyn Fn...>` — accepts `impl Fn... + 'static` directly |
| `#[children]` | Child collection | `Vec<AnyElement>`, `SmallVec<[AnyElement; N]>`, or `Option<AnyElement>` (single-child, zero heap allocation) |
| `#[slot]` | Optional named slot | `Option<AnyElement>` (single) or `Vec<AnyElement>` (multiple); pass via prop or `<div slot="name">` |
| `#[style]` | Class/style forwarding | `gpui::StyleRefinement` — implements `gpui::Styled` on the generated builder |
| `#[context]` | Render-time GPUI context | `&mut Window` or `&mut App`, supplied by GPUI rather than passed as a prop |

Unsuffixed numeric defaults infer the declared primitive field type (`#[prop(default = 7)] value: u32`,
`#[prop(default = 7.0)] ratio: f32`), while suffixed numbers and strings (`"ready"` for `SharedString`)
use `Into` conversions. Async/unsafe functions and destructured parameters are not supported.
The original function name becomes a zero-argument builder constructor (`Badge().label("Inbox")`), and module-qualified tags (`<ui::Badge ... />`) work without extra configuration.

## Struct components and deprecation

Named structs use the same prop annotations. Implement `RenderOnce` and derive
`gpui::IntoElement` to render the built value:

```rust
#[component]
#[derive(gpui::IntoElement)]
struct Panel {
    title: gpui::SharedString,
    #[prop(default)] compact: bool,
    #[children] children: Vec<gpui::AnyElement>,
}
impl gpui::RenderOnce for Panel {
    fn render(self, _: &mut gpui::Window, _: &mut gpui::App) -> impl gpui::IntoElement {
        div().child(self.title).children(self.children)
    }
}
// rsx! { <Panel title="Inbox" compact><span>{"Hello"}</span></Panel> }
```

Put `#[deprecated(note = "use NewPanel")]` on a `#[component]` struct or function to
warn at `<Panel ...>` and `Panel()` call sites. Generated internals suppress their own
warnings; callers still receive the deprecation notice.
