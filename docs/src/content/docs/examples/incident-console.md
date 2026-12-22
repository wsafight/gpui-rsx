---
title: Incident Console
description: Architecture walkthrough of a modular, multi-pane GPUI-RSX desktop app with 100k-row virtualization and an event timeline.
---

The **Incident Console** is a complete native GPUI operations dashboard built with GPUI-RSX. It models a real-world incident queue—complete with severity filters, owner assignment, lifecycle transitions, 100k-row virtualization, and an event timeline—running entirely on deterministic local sample data.

![Incident Console showing the incident queue, operational metrics, and selected incident details](/gpui-rsx/incident-console.webp)

## Run It Locally

Launch from the repository root using the locked demo toolchain:

```bash
cargo run --manifest-path demo/Cargo.toml --bin incident_console --locked
```

> Want to test large-scale virtualization immediately? Start with `RSX_DEMO_ROWS=100000` or click the `1k` / `10k` / `100k` buttons inside the app.

The window opens at `1320 × 820` with three coordinated panes: navigation rail, incident queue, and detail inspector.

## Feature & Interaction Overview

| Area | Behavior |
| --- | --- |
| **Scope** | Switch between active, unassigned, and historical incidents |
| **Severity** | Filter the queue by critical, high, or medium severity |
| **Sorting** | Toggle between customer impact and newest signal |
| **Automation** | Pause or enable automatic owner assignment for simulated signals |
| **Lifecycle** | Advance incidents across `Triggered` → `Investigating` → `Monitoring` → `Resolved` |
| **Timeline** | Inspect alert, action, recovery, and note events for the selected incident |
| **Simulation** | Inject deterministic production signals with zero external services |

## Modular File Structure

Following the [Best Practices](/gpui-rsx/guides/best-practices/#structure-views-by-workflow) boundary, the app splits by **workflow domain** rather than tiny individual widgets:

```text
demo/src/bin/incident_console/
├── main.rs         Window bootstrap only
├── domain.rs       Incident types and lifecycle rules
├── model.rs        Derived state snapshots and transitions
├── sample_data.rs  Initial dataset and deterministic signals
├── view.rs         Top-level composition and header metrics
├── sidebar.rs      Scopes, automation toggle, and history
├── queue.rs        Filters and virtualized incident rows
├── details.rs      Overview actions and event timeline
└── tests.rs        Metrics, lifecycle, simulation, and recovery tests
```

## Key Architectural Patterns

### 1. Derived View Snapshots

`view.rs` reads the cached snapshot for the sidebar counts. The queue reads the sorted indices from the same snapshot. The details pane looks up the selected incident by ID, so sorting does not change which incident you are inspecting. Here is the view without its header and metrics:

```rust
let snapshot = self.snapshot();
let selected = self.selected_incident();
let sidebar = sidebar::render(self, &snapshot.stats, cx);
let queue = queue::render(self, cx);
let details = details::render(self, selected, cx);

rsx! {
    <div class="size-full flex bg-demo-canvas">
        {sidebar}
        <main class="flex flex-1 min-w-0">
            {queue}
            {details}
        </main>
    </div>
}
```

### 2. Data-Driven Controls with Keyed Loops

Filter pills are generated from a static slice using standard Rust loops, `key` for stable listener identity, and `rsx_listener!(cx, notify, ...)` to keep mutations concise:

```rust
{for filter in SeverityFilter::OPTIONS.iter() {
    <button
        key={filter.label()}
        class="px-10 py-6 rounded-md cursor-pointer"
        hoverClass="bg-demo-raised"
        onClick={rsx_listener!(cx, notify, {
            let filter = *filter;
            move |view, _, _window, _cx| {
                view.set_severity_filter(filter);
            }
        })}
    >
        {filter.label()}
    </button>
}}
```

### 3. Virtualized 100k-Row Queue

`queue.rs` uses GPUI's `uniform_list` for rows of equal height (`72px`). The callback receives a range of positions in the filtered queue. Map each position to the original record before calling `render_row`:

```rust
let snapshot = view.snapshot();
range
    .filter_map(|index| {
        let position = *snapshot.visible_indices.get(index)?;
        let incident = view.incidents().get(position)?;
        Some(render_row(view, incident, cx))
    })
    .collect()
```

Selecting a row or switching detail tabs reuses the snapshot. Changing the filters, sort order or data rebuilds it. See [Profiling a native list](/gpui-rsx/performance/native/) to measure how many rows are built in a frame.

### 4. Centralized Tokens & Clean Empty States

- **Design tokens:** Shared surfaces (`bg-demo-canvas`, `bg-demo-surface`, `text-demo-muted`) live in `demo/rsx.toml` instead of repeating raw hex colors.
- **Empty states:** When filters exclude every item, the queue offers **Reset filters**; when the active queue is empty, **Simulate incident** injects a new signal.

## Run Tests & Explore Source

```bash
cargo test --manifest-path demo/Cargo.toml --bin incident_console --locked
```

Browse the [complete source on GitHub](https://github.com/wsafight/gpui-rsx/tree/main/demo/src/bin/incident_console), or see [Runnable Demos](/gpui-rsx/examples/demos/) for smaller single-concept examples.
