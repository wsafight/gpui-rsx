//! Side-by-side comparison of handwritten GPUI vs GPUI-RSX using identical data, layout,
//! and interaction, reporting demo data cost separately from element construction cost.
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, div, px, rgb,
};
use gpui_rsx::rsx;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
struct RowItem {
    id: usize,
    title: SharedString,
    tag: &'static str,
    active: bool,
}

fn dataset(count: usize) -> Vec<RowItem> {
    (0..count)
        .map(|i| RowItem {
            id: i,
            title: SharedString::from(format!("Service node #{i}")),
            tag: if i % 3 == 0 { "critical" } else { "normal" },
            active: i % 2 == 0,
        })
        .collect()
}

fn filter_active(items: &[RowItem], only_active: bool) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| !only_active || item.active)
        .map(|(idx, _)| idx)
        .collect()
}

fn build_handwritten_list(items: &[RowItem], visible: &[usize], selected: usize) -> AnyElement {
    let mut container = div().flex().flex_col().gap(px(4.0)).p(px(12.0));
    for &idx in visible {
        let item = &items[idx];
        let is_selected = item.id == selected;
        let row = div()
            .id(("hw-row", item.id))
            .flex()
            .items_center()
            .justify_between()
            .px(px(10.0))
            .py(px(6.0))
            .rounded(px(6.0))
            .bg(if is_selected { rgb(0x1e293b) } else { rgb(0x0f172a) })
            .child(div().text_sm().text_color(rgb(0xf8fafc)).child(item.title.clone()))
            .child(div().text_xs().text_color(rgb(0x94a3b8)).child(item.tag));
        container = container.child(row);
    }
    container.into_any_element()
}

fn build_rsx_list(items: &[RowItem], visible: &[usize], selected: usize) -> AnyElement {
    rsx! {
        <div class="flex flex-col gap-4 p-12">
            {for &idx in visible {
                <div
                    id={("rsx-row", items[idx].id)}
                    class={if items[idx].id == selected {
                        "flex items-center justify-between px-10 py-6 rounded-[6px] bg-[#1e293b]"
                    } else {
                        "flex items-center justify-between px-10 py-6 rounded-[6px] bg-[#0f172a]"
                    }}
                >
                    <div class="text-sm text-[#f8fafc]">{items[idx].title.clone()}</div>
                    <div class="text-xs text-[#94a3b8]">{items[idx].tag}</div>
                </div>
            }}
        </div>
    }
    .into_any_element()
}

fn main() {
    let count: usize = std::env::var("RSX_COMPARE_ROWS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(500);
    let rounds: usize = 50;
    let items = dataset(count);

    let demo_start = Instant::now();
    let mut visible = Vec::new();
    for r in 0..rounds {
        visible = filter_active(&items, r % 2 == 0);
    }
    let demo_ms = demo_start.elapsed().as_secs_f64() * 1000.0 / rounds as f64;

    let hw_start = Instant::now();
    for r in 0..rounds {
        let el = build_handwritten_list(&items, &visible, r % count.max(1));
        std::hint::black_box(el);
    }
    let handwritten_ms = hw_start.elapsed().as_secs_f64() * 1000.0 / rounds as f64;

    let rsx_start = Instant::now();
    for r in 0..rounds {
        let el = build_rsx_list(&items, &visible, r % count.max(1));
        std::hint::black_box(el);
    }
    let rsx_ms = rsx_start.elapsed().as_secs_f64() * 1000.0 / rounds as f64;

    println!(
        "{{\"rows\":{count},\"visible\":{},\"demo_filter_ms\":{demo_ms:.4},\"handwritten_build_ms\":{handwritten_ms:.4},\"rsx_build_ms\":{rsx_ms:.4}}}",
        visible.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handwritten_and_rsx_builders_share_data_and_construct_elements() {
        let items = dataset(20);
        let visible = filter_active(&items, true);
        assert_eq!(visible.len(), 10);
        let _hw = build_handwritten_list(&items, &visible, 2);
        let _rsx = build_rsx_list(&items, &visible, 2);
    }
}
