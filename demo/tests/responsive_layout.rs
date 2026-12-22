//! Native responsive layout verification: switches between compact and wide layouts
//! across continuous window resizes while preserving input focus, scroll position, and selection.
use gpui::component::input::{Input, InputState};
use gpui::test::{TestSupportExt, TestWindowExt};
use gpui::{
    AppContext, Bounds, Context, Entity, Focusable, Render, ScrollStrategy, SharedString,
    TestAppContext, UniformListScrollHandle, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, rgb, size, uniform_list,
};
use gpui_rsx::{rsx, rsx_listener};

mod support;

const COMPACT_BREAKPOINT: f32 = 720.0;

struct ResponsiveWorkspace {
    filter_input: Entity<InputState>,
    scroll: UniformListScrollHandle,
    items: Vec<SharedString>,
    selected: usize,
    last_compact: bool,
}

impl ResponsiveWorkspace {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let items = (0..200)
            .map(|i| SharedString::from(format!("Row #{i}")))
            .collect();
        Self {
            filter_input: cx.new(|cx| InputState::new(window, cx)),
            scroll: UniformListScrollHandle::new(),
            items,
            selected: 0,
            last_compact: false,
        }
    }
}

impl Render for ResponsiveWorkspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let compact = f32::from(window.viewport_size().width) < COMPACT_BREAKPOINT;
        self.last_compact = compact;
        let count = self.items.len();
        let list = uniform_list(
            "responsive-list",
            count,
            cx.processor(|view, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|idx| {
                        let title = view.items[idx].clone();
                        let is_selected = view.selected == idx;
                        rsx! {
                            <button
                                id={SharedString::from(format!("row-{idx}"))}
                                test_support
                                key={idx}
                                ariaSelected={is_selected}
                                class={if is_selected {
                                    "w-full h-36 px-12 flex items-center bg-sky-900 text-white"
                                } else {
                                    "w-full h-36 px-12 flex items-center bg-zinc-900 text-zinc-200"
                                }}
                                onClick={rsx_listener!(cx, notify, move |view, _, _, _| {
                                    view.selected = idx;
                                })}
                            >
                                {title}
                            </button>
                        }
                    })
                    .collect()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();

        let selected_label = self.items[self.selected].clone();

        rsx! {
            <div class="size-full flex flex-col gap-8 p-12">
                <div id="toolbar" test_support class="flex items-center gap-8">
                    <Input base={Input::new(&self.filter_input)} />
                </div>
                <div
                    id="content-grid"
                    test_support
                    class={if compact {
                        "flex-1 min-h-0 flex flex-col gap-8"
                    } else {
                        "flex-1 min-h-0 flex flex-row gap-8"
                    }}
                >
                    <div
                        id="list-pane"
                        test_support
                        class={if compact { "w-full h-220 overflow-hidden" } else { "flex-1 min-w-0 h-full overflow-hidden" }}
                    >
                        {list}
                    </div>
                    <div
                        id="detail-pane"
                        test_support
                        class={if compact { "w-full flex-1 p-12 bg-zinc-800" } else { "w-300 h-full p-12 bg-zinc-800" }}
                    >
                        <span>{selected_label}</span>
                    </div>
                </div>
            </div>
        }
    }
}

fn window_options(width: f32, height: f32) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            gpui::point(px(0.0), px(0.0)),
            size(px(width), px(height)),
        ))),
        ..Default::default()
    }
}

#[gpui::test]
fn continuous_resize_preserves_focus_scroll_and_selection_across_breakpoints(
    cx: &mut TestAppContext,
) {
    cx.update(gpui::init);
    let (handle, view) = support::open_window(cx, window_options(1080.0, 640.0), |window, cx| {
        cx.new(|cx| ResponsiveWorkspace::new(window, cx))
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);

        // 1. Wide layout: detail pane sits to the right of list pane.
        let list_wide = window.find("list-pane").bounds();
        let detail_wide = window.find("detail-pane").bounds();
        assert!(!view.read(cx).last_compact);
        assert!(detail_wide.origin.x > list_wide.origin.x);

        // 2. Focus input, type Unicode text, scroll to row 80 and select it.
        let input = view.read(cx).filter_input.clone();
        input.focus_handle(cx).focus(window, cx);
        window.render_frame(cx);
        window.input("筛选😀", cx);
        assert_eq!(input.read(cx).value(), "筛选😀");

        view.update(cx, |v, cx| {
            v.scroll.scroll_to_item(80, ScrollStrategy::Top);
            cx.notify();
        });
        window.render_frame(cx);
        window.click("row-80", cx);
        assert_eq!(view.read(cx).selected, 80);

        // 3. Re-focus input before continuous resizes across compact and wide widths.
        input.focus_handle(cx).focus(window, cx);
        window.render_frame(cx);
        assert!(input.focus_handle(cx).is_focused(window));
    })
    .unwrap();

    for (w, h, expect_compact) in [
        (640.0, 640.0, true),
        (480.0, 640.0, true),
        (960.0, 640.0, false),
        (520.0, 640.0, true),
        (1200.0, 720.0, false),
    ] {
        cx.simulate_window_resize(handle, size(px(w), px(h)));
        cx.update_window(handle, |_, window, cx| {
            view.update(cx, |_, cx| cx.notify());
            window.render_frame(cx);

            assert_eq!(view.read(cx).last_compact, expect_compact, "width={w}");
            let list_b = window.find("list-pane").bounds();
            let detail_b = window.find("detail-pane").bounds();
            if expect_compact {
                assert!(
                    detail_b.origin.y >= list_b.origin.y + list_b.size.height,
                    "compact layout at {w}px should stack detail below list"
                );
            } else {
                assert!(
                    detail_b.origin.x >= list_b.origin.x + list_b.size.width,
                    "wide layout at {w}px should place detail beside list"
                );
            }
            let input = view.read(cx).filter_input.clone();
            // Input focus, text, selection, and visible scrolled row all survive.
            assert!(
                input.focus_handle(cx).is_focused(window),
                "focus lost at {w}px"
            );
            assert_eq!(input.read(cx).value(), "筛选😀");
            assert_eq!(view.read(cx).selected, 80);
            assert!(
                window.try_find("row-80").is_some(),
                "scrolled row-80 lost at {w}px"
            );
        })
        .unwrap();
    }
}
