---
title: Slots and styles
description: Route children into a dialog body and footer, then forward `class` to the root element.
---

Route children into a dialog body and footer, then forward `class` to the root element.

Combine `#[slot]` and `#[style]` to build reusable layout shells that accept `class` utilities and named regions cleanly:

```rust
#[component]
fn Dialog(
    title: SharedString,
    #[style] style: StyleRefinement,
    #[slot] footer: Option<AnyElement>,
    #[children] body: Vec<AnyElement>,
) -> impl IntoElement {
    let mut root = div().flex().flex_col().gap_3();
    *root.style() = style;
    rsx! {
        <div base={root}>
            <h2 class="text-lg font-bold">{title}</h2>
            <div class="flex-1">{...body}</div>
            {if let Some(footer) = footer { footer } else { div().into_any_element() }}
        </div>
    }
}

let modal = rsx! {
    <Dialog title="Delete Project" class="p-16 rounded-lg bg-white">
        <p>{"This action cannot be undone."}</p>
        <div slot="footer" class="flex justify-end gap-8">
            <Button("confirm") label="Delete" />
        </div>
    </Dialog>
};
```

## How children are routed

- `#[children]` collects the body.
- `slot="footer"` sends the entire element to the optional footer.
- `#[style]` enables the `Styled` implementation. Assign the refinement to the root before using `base`.
