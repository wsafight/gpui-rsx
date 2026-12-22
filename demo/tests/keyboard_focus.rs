//! Native keyboard & focus verification: validates tab focus order, keyboard activation,
//! and assistive-technology metadata (contrasting plain `<button>` with accessible controls).
use gpui::test::{TestSupportExt, TestWindowExt};
use gpui::{
    AppContext, Context, FocusHandle, KeyDownEvent, Render, Role, TestAppContext, Window,
    WindowOptions, div, prelude::*, px, rgb,
};
use gpui_rsx::{rsx, rsx_listener};

mod support;

struct KeyboardWorkbench {
    first: FocusHandle,
    second: FocusHandle,
    third: FocusHandle,
    plain_clicks: usize,
    accessible_activations: usize,
    last_key: String,
}

impl KeyboardWorkbench {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            first: cx.focus_handle().tab_index(1).tab_stop(true),
            second: cx.focus_handle().tab_index(2).tab_stop(true),
            third: cx.focus_handle().tab_index(3).tab_stop(true),
            plain_clicks: 0,
            accessible_activations: 0,
            last_key: String::new(),
        }
    }
}

impl Render for KeyboardWorkbench {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let first = self.first.clone();
        let second = self.second.clone();
        let third = self.third.clone();

        rsx! {
            <div class="size-full flex flex-col gap-12 p-20">
                // A plain `<button>` tag expands to `gpui::div()` and does NOT automatically
                // carry native button role, focusability, or keyboard activation.
                <button
                    id="plain-button"
                    test_support
                    class="w-160 h-36 px-12 bg-zinc-700 text-white"
                    onClick={rsx_listener!(cx, notify, |view, _, _, _| {
                        view.plain_clicks += 1;
                    })}
                >
                    {"Plain tag"}
                </button>

                // Accessible keyboard-operable control with explicit role, ariaLabel, focus handle,
                // and Enter/Space keyboard activation.
                <button
                    id="action-primary"
                    test_support
                    role={Role::Button}
                    ariaLabel="Deploy release"
                    trackFocus={&first}
                    class="w-160 h-36 px-12 bg-teal-700 text-white"
                    onClick={rsx_listener!(cx, notify, |view, _, _, _| {
                        view.accessible_activations += 1;
                    })}
                    onKeyDown={rsx_listener!(cx, notify, |view, event: &KeyDownEvent, _, _| {
                        view.last_key = event.keystroke.key.clone();
                    })}
                >
                    {"Deploy"}
                </button>

                <button
                    id="action-secondary"
                    test_support
                    role={Role::Button}
                    ariaLabel="Cancel deployment"
                    trackFocus={&second}
                    class="w-160 h-36 px-12 bg-zinc-600 text-white"
                >
                    {"Cancel"}
                </button>

                <div
                    id="status-toggle"
                    test_support
                    role={Role::CheckBox}
                    ariaLabel="Enable notifications"
                    ariaSelected={self.accessible_activations > 0}
                    trackFocus={&third}
                    class="w-160 h-36 px-12 bg-zinc-800 text-white"
                >
                    {"Notifications"}
                </div>
            </div>
        }
    }
}

#[gpui::test]
fn focus_order_keyboard_activation_and_a11y_metadata_work_in_native_window(
    cx: &mut TestAppContext,
) {
    cx.update(gpui::init);
    let (handle, view) = support::open_window(cx, WindowOptions::default(), |_, cx| {
        cx.new(KeyboardWorkbench::new)
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);

        // 1. Plain `<button>` has no native Role::Button or ariaLabel by itself.
        let plain = window.find("plain-button");
        assert_eq!(plain.role(), None);
        assert_eq!(plain.label(), None);

        // 2. Accessible controls expose role, assistive-tech name, and state.
        let primary = window.find("action-primary");
        assert_eq!(primary.role(), Some(Role::Button));
        assert_eq!(primary.label(), Some("Deploy release"));

        let toggle = window.find("status-toggle");
        assert_eq!(toggle.role(), Some(Role::CheckBox));
        assert_eq!(toggle.label(), Some("Enable notifications"));
        assert_eq!(toggle.selected(), Some(false));

        // 3. Focus navigation follows tab_index order (first -> second -> third -> prev).
        let first = view.read(cx).first.clone();
        let second = view.read(cx).second.clone();
        let third = view.read(cx).third.clone();

        window.focus(&first, cx);
        window.render_frame(cx);
        assert!(first.is_focused(window));

        // Keyboard Enter activates the focused accessible button via native click semantics.
        window.press("enter", cx);
        assert_eq!(view.read(cx).accessible_activations, 1);
        assert_eq!(view.read(cx).last_key, "enter");
        assert_eq!(window.find("status-toggle").selected(), Some(true));

        // Keyboard Space also triggers keyboard activation.
        window.press("space", cx);
        assert_eq!(view.read(cx).accessible_activations, 2);
        assert_eq!(view.read(cx).last_key, "space");

        // Advance focus forward and backward through the tab stops.
        window.focus_next(cx);
        window.render_frame(cx);
        assert!(second.is_focused(window));

        window.focus_next(cx);
        window.render_frame(cx);
        assert!(third.is_focused(window));

        window.focus_prev(cx);
        window.render_frame(cx);
        assert!(second.is_focused(window));
    })
    .unwrap();
}
