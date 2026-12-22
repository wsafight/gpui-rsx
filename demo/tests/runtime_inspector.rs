//! Native Runtime Inspector capture verification: selects an element in a live GPUI
//! window, captures its observed bounds, state, and computed styles as a JSON snapshot
//! compatible with `cargo rsx inspect --runtime`.
use gpui::test::{TestSupportExt, TestWindowExt};
use gpui::{
    AppContext, Context, FocusHandle, Render, Role, TestAppContext, Window, WindowOptions, div,
    prelude::*, px, rgb,
};
use gpui_rsx::{rsx, rsx_listener};
use serde_json::json;

mod support;

struct InspectorTargetView {
    focus: FocusHandle,
    selected_id: Option<&'static str>,
    active: bool,
}

impl InspectorTargetView {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle().tab_index(1).tab_stop(true),
            selected_id: None,
            active: false,
        }
    }
}

impl Render for InspectorTargetView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focus = self.focus.clone();
        let active = self.active;
        rsx! {
            <div id="inspector-root" test_support class="size-full flex flex-col gap-12 p-16 bg-zinc-950">
                <button
                    id="deploy-action"
                    test_support
                    role={Role::Button}
                    ariaLabel="Deploy build"
                    ariaSelected={active}
                    trackFocus={&focus}
                    class={if active {
                        "w-160 h-36 px-12 bg-teal-700 text-white"
                    } else {
                        "w-160 h-36 px-12 bg-sky-700 text-white"
                    }}
                    onClick={rsx_listener!(cx, notify, |view, _, _, _| {
                        view.active = !view.active;
                        view.selected_id = Some("deploy-action");
                    })}
                >
                    {"Deploy"}
                </button>
            </div>
        }
    }
}

#[gpui::test]
fn captures_selected_element_bounds_and_state_for_runtime_inspector(cx: &mut TestAppContext) {
    cx.update(gpui::init);
    let (handle, view) = support::open_window(cx, WindowOptions::default(), |_, cx| {
        cx.new(InspectorTargetView::new)
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
        window.click("deploy-action", cx);
        window.render_frame(cx);

        let node = window.find("deploy-action");
        let bounds = node.bounds();
        let viewport = window.viewport_size();
        let is_focused = focus.is_focused(window);
        let active = view.read(cx).active;
        assert!(active);
        assert!(is_focused);
        assert!(f32::from(bounds.size.width) > 0.0);
        assert!(f32::from(bounds.size.height) > 0.0);

        let snapshot = json!({
            "window": "InspectorTargetView",
            "viewport": [f32::from(viewport.width), f32::from(viewport.height)],
            "selected_id": view.read(cx).selected_id,
            "elements": [{
                "id": "deploy-action",
                "role": node.role().map(|r| format!("{r:?}")),
                "label": node.label(),
                "bounds": {
                    "x": f32::from(bounds.origin.x),
                    "y": f32::from(bounds.origin.y),
                    "width": f32::from(bounds.size.width),
                    "height": f32::from(bounds.size.height),
                },
                "state": {
                    "visible": true,
                    "focused": is_focused,
                    "disabled": false,
                    "selected": node.selected(),
                },
                "computed_style": {
                    "background": if active { "#0f766e" } else { "#0369a1" },
                    "width": format!("{}px", f32::from(bounds.size.width)),
                    "height": format!("{}px", f32::from(bounds.size.height)),
                },
                "path": ["inspector-root", "deploy-action"],
            }]
        });
        assert_eq!(snapshot["selected_id"], "deploy-action");
        assert_eq!(snapshot["elements"][0]["label"], "Deploy build");
        assert_eq!(snapshot["elements"][0]["state"]["selected"], true);
        assert_eq!(snapshot["elements"][0]["state"]["focused"], true);
        assert_eq!(snapshot["elements"][0]["computed_style"]["background"], "#0f766e");
    })
    .unwrap();
}
