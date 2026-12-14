---
title: Missing or unstable IDs
description: Identify rows that require a stable `key` or an explicit `id`.
---

Identify rows that require a stable `key` or an explicit `id`.

## Stateful Element in Loop Has No `id` or `key`

Repeated stateful elements need unique IDs:

```rust
// Wrong
rsx! {
    <ul>
        {for item in &self.items {
            <li onClick={handler}>{item.name.as_str()}</li>
        }}
    </ul>
}

// Correct
rsx! {
    <ul>
        {for item in &self.items {
            <li key={item.id} onClick={handler}>{item.name.as_str()}</li>
        }}
    </ul>
}
```

`key` only matters when the element needs an ID. On plain layout rows, it is ignored.

## Auto ID Changed After Refactor

Auto IDs include source file, line, and column. If identity must survive moving code, use an explicit `id`:

```rust
rsx! {
    <button id="settings-save" onClick={handler}>
        {"Save"}
    </button>
}
```
