---
title: Rendering long lists
description: Borrow items in the render loop, give interactive rows a stable identity and build only visible rows for large datasets.
---

Borrow items in the render loop, give interactive rows a stable identity and build only visible rows for large datasets.

## Prefer References in Lists

Avoid unnecessary cloning in render loops:

```rust
rsx! {
    <ul>
        {for item in &self.items {
            <li>{item.name.as_str()}</li>
        }}
    </ul>
}
```

## Interactive rows

If an interactive row is repeated, add a `key`:

```rust
rsx! {
    <ul>
        {for item in &self.items {
            <li key={item.id} onClick={cx.listener(Self::select_item)}>
                {item.name.as_str()}
            </li>
        }}
    </ul>
}
```

## Virtualized lists

When a list can grow past a few hundred uniform-height rows, switch from `{for ...}` to `<uniform_list>` so GPUI only builds the visible slice on each frame:

```rust
rsx! {
    <uniform_list
        id="incident-rows"
        count={self.rows.len()}
        class="flex-1 size-full"
        render={cx.processor(|view, range, _window, cx| {
            range.map(|ix| view.render_row(ix, cx)).collect()
        })}
    />
}
```

[See the incident queue in a native app](/gpui-rsx/examples/incident-console/)
