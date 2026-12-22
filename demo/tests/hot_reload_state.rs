//! Native state-preserving hot-reload verification: confirms that style and layout
//! revisions preserve input text, focus, list selection, and scroll position, while
//! incompatible state schema changes emit an explicit reason and fall back to restart.
use gpui::component::input::{Input, InputState};
use gpui::test::{TestSupportExt, TestWindowExt};
use gpui::{
    AppContext, Context, Entity, Focusable, Render, ScrollStrategy, SharedString, TestAppContext,
    UniformListScrollHandle, Window, WindowOptions, div, prelude::*, px, uniform_list,
};
use gpui_rsx::{rsx, rsx_listener};

mod support;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LayoutRevision {
    V1CompactHeader,
    V2SpaciousTealHeader,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ReloadOutcome {
    Patched,
    RestartRequired(String),
}

struct HotPatchView {
    schema_version: u32,
    revision: LayoutRevision,
    search_input: Entity<InputState>,
    scroll: UniformListScrollHandle,
    items: Vec<SharedString>,
    selected: usize,
    last_notice: Option<String>,
}

impl HotPatchView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let items = (0..180)
            .map(|i| SharedString::from(format!("Item #{i}")))
            .collect();
        Self {
            schema_version: 1,
            revision: LayoutRevision::V1CompactHeader,
            search_input: cx.new(|cx| InputState::new(window, cx)),
            scroll: UniformListScrollHandle::new(),
            items,
            selected: 0,
            last_notice: None,
        }
    }

    fn apply_patch(
        &mut self,
        target_schema: u32,
        next_revision: LayoutRevision,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ReloadOutcome {
        if target_schema != self.schema_version {
            let notice = format!(
                "Incompatible state schema v{} -> v{}; falling back to full restart",
                self.schema_version, target_schema
            );
            // Full restart resets transient UI state and records the fallback reason.
            self.schema_version = target_schema;
            self.revision = next_revision;
            self.search_input = cx.new(|cx| InputState::new(window, cx));
            self.scroll = UniformListScrollHandle::new();
            self.selected = 0;
            self.last_notice = Some(notice.clone());
            cx.notify();
            return ReloadOutcome::RestartRequired(notice);
        }
        self.revision = next_revision;
        self.last_notice = None;
        cx.notify();
        ReloadOutcome::Patched
    }
}

impl Render for HotPatchView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.items.len();
        let revision = self.revision;
        let list = uniform_list(
            "hot-reload-list",
            count,
            cx.processor(|view, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|idx| {
                        let title = view.items[idx].clone();
                        let is_selected = view.selected == idx;
                        let row_class = match (view.revision, is_selected) {
                            (LayoutRevision::V1CompactHeader, true) => {
                                "w-full h-36 px-12 flex items-center bg-sky-900 text-white"
                            }
                            (LayoutRevision::V1CompactHeader, false) => {
                                "w-full h-36 px-12 flex items-center bg-zinc-900 text-zinc-200"
                            }
                            (LayoutRevision::V2SpaciousTealHeader, true) => {
                                "w-full h-36 px-16 flex items-center bg-teal-700 text-white"
                            }
                            (LayoutRevision::V2SpaciousTealHeader, false) => {
                                "w-full h-36 px-16 flex items-center bg-slate-900 text-slate-200"
                            }
                        };
                        rsx! {
                            <button
                                id={SharedString::from(format!("item-{idx}"))}
                                test_support
                                key={idx}
                                ariaSelected={is_selected}
                                class={row_class}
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

        let header_class = match revision {
            LayoutRevision::V1CompactHeader => "flex items-center gap-8 p-8 bg-zinc-800",
            LayoutRevision::V2SpaciousTealHeader => "flex items-center gap-16 p-16 bg-teal-900",
        };
        let revision_label = match revision {
            LayoutRevision::V1CompactHeader => "rev-1",
            LayoutRevision::V2SpaciousTealHeader => "rev-2",
        };

        rsx! {
            <div class="size-full flex flex-col gap-8 p-12">
                <div id="header" test_support class={header_class}>
                    <span id="revision-badge" test_support>{revision_label}</span>
                    <Input base={Input::new(&self.search_input)} />
                </div>
                <div id="list-container" test_support class="flex-1 min-h-0 overflow-hidden">
                    {list}
                </div>
            </div>
        }
    }
}

#[gpui::test]
fn style_patch_preserves_state_and_incompatible_schema_falls_back_to_restart(
    cx: &mut TestAppContext,
) {
    cx.update(gpui::init);
    let (handle, view) = support::open_window(cx, WindowOptions::default(), |window, cx| {
        cx.new(|cx| HotPatchView::new(window, cx))
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let header_v1 = window.find("header").bounds();

        // 1. Populate input, scroll down to row 75, select it, and keep focus on input.
        let input = view.read(cx).search_input.clone();
        input.focus_handle(cx).focus(window, cx);
        window.render_frame(cx);
        window.input("热更新状态", cx);
        assert_eq!(input.read(cx).value(), "热更新状态");

        view.update(cx, |v, cx| {
            v.scroll.scroll_to_item(75, ScrollStrategy::Top);
            cx.notify();
        });
        window.render_frame(cx);
        window.click("item-75", cx);
        assert_eq!(view.read(cx).selected, 75);

        input.focus_handle(cx).focus(window, cx);
        window.render_frame(cx);
        assert!(input.focus_handle(cx).is_focused(window));

        // 2. Apply a compatible style/layout patch (same state schema v1).
        let outcome = view.update(cx, |v, cx| {
            v.apply_patch(1, LayoutRevision::V2SpaciousTealHeader, window, cx)
        });
        assert_eq!(outcome, ReloadOutcome::Patched);
        window.render_frame(cx);

        // Layout updated, while input value, focus, selection, and scrolled item all survive.
        let header_v2 = window.find("header").bounds();
        assert!(header_v2.size.height > header_v1.size.height);
        let input_after = view.read(cx).search_input.clone();
        assert!(input_after.focus_handle(cx).is_focused(window));
        assert_eq!(input_after.read(cx).value(), "热更新状态");
        assert_eq!(view.read(cx).selected, 75);
        assert!(window.try_find("item-75").is_some());

        // 3. An incompatible state schema change warns clearly and falls back to restart.
        let fallback = view.update(cx, |v, cx| {
            v.apply_patch(2, LayoutRevision::V2SpaciousTealHeader, window, cx)
        });
        match fallback {
            ReloadOutcome::RestartRequired(msg) => {
                assert!(msg.contains("Incompatible state schema v1 -> v2"));
                assert!(msg.contains("falling back to full restart"));
            }
            ReloadOutcome::Patched => panic!("expected restart fallback for schema change"),
        }
        window.render_frame(cx);
        assert_eq!(view.read(cx).selected, 0);
        assert_eq!(view.read(cx).search_input.read(cx).value(), "");
        assert!(view.read(cx).last_notice.is_some());
    })
    .unwrap();
}
