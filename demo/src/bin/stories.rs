//! Native GPUI Component Workbench (`cargo rsx stories`).
//! Loads sample component data in a real GPUI window and switches props, width presets,
//! light/dark theme, and default/loading/disabled/error states.
mod common;

use gpui::prelude::FluentBuilder;
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};
use gpui_rsx::{rsx, rsx_listener};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StoryTheme {
    Light,
    Dark,
}

impl StoryTheme {
    fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StoryState {
    Default,
    Loading,
    Disabled,
    Error,
}

impl StoryState {
    const ALL: [Self; 4] = [Self::Default, Self::Loading, Self::Disabled, Self::Error];

    fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Loading => "Loading",
            Self::Disabled => "Disabled",
            Self::Error => "Error",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WidthPreset {
    Compact,
    Medium,
    Wide,
}

impl WidthPreset {
    const ALL: [Self; 3] = [Self::Compact, Self::Medium, Self::Wide];

    fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact 420px",
            Self::Medium => "Medium 720px",
            Self::Wide => "Wide 1040px",
        }
    }

    fn width_px(self) -> f32 {
        match self {
            Self::Compact => 420.0,
            Self::Medium => 720.0,
            Self::Wide => 1040.0,
        }
    }
}

#[derive(Clone, Debug)]
struct StoryFixture {
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    badge: &'static str,
    action_label: &'static str,
}

const FIXTURES: &[StoryFixture] = &[
    StoryFixture {
        id: "deploy-card",
        title: "Release 0.17.0 Pipeline",
        subtitle: "All 25 checks passed across macOS, Linux, and Windows.",
        badge: "Ready",
        action_label: "Deploy release",
    },
    StoryFixture {
        id: "billing-alert",
        title: "Usage Quota Warning",
        subtitle: "Workspace reached 85% of monthly compute allocation.",
        badge: "Warning",
        action_label: "Review quota",
    },
];

struct StoriesWorkbench {
    selected_fixture: usize,
    theme: StoryTheme,
    state: StoryState,
    width: WidthPreset,
    elevated: bool,
    show_badge: bool,
    click_count: usize,
}

impl Default for StoriesWorkbench {
    fn default() -> Self {
        let theme = match std::env::var("RSX_STORY_THEME").as_deref() {
            Ok("light") => StoryTheme::Light,
            _ => StoryTheme::Dark,
        };
        let state = match std::env::var("RSX_STORY_STATE").as_deref() {
            Ok("loading") => StoryState::Loading,
            Ok("disabled") => StoryState::Disabled,
            Ok("error") => StoryState::Error,
            _ => StoryState::Default,
        };
        let width = match std::env::var("RSX_STORY_WIDTH")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
        {
            Some(w) if w <= 480 => WidthPreset::Compact,
            Some(w) if w <= 840 => WidthPreset::Medium,
            _ => WidthPreset::Wide,
        };
        Self {
            selected_fixture: 0,
            theme,
            state,
            width,
            elevated: true,
            show_badge: true,
            click_count: 0,
        }
    }
}

impl StoriesWorkbench {
    fn fixture(&self) -> &'static StoryFixture {
        &FIXTURES[self.selected_fixture % FIXTURES.len()]
    }

    fn render_preview_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let fixture = self.fixture();
        let dark = self.theme == StoryTheme::Dark;
        let card_bg = if dark { rgb(0x18181b) } else { rgb(0xffffff) };
        let card_border = if self.state == StoryState::Error {
            rgb(0xe11d48)
        } else if dark {
            rgb(0x27272a)
        } else {
            rgb(0xe4e4e7)
        };
        let title_color = if dark { rgb(0xfafafa) } else { rgb(0x09090b) };
        let muted_color = if dark { rgb(0xa1a1aa) } else { rgb(0x52525b) };
        let action_bg = match self.state {
            StoryState::Disabled => rgb(0x52525b),
            StoryState::Error => rgb(0xe11d48),
            StoryState::Loading => rgb(0x0284c7),
            StoryState::Default => rgb(0x0d9488),
        };
        let action_text: SharedString = match self.state {
            StoryState::Loading => "Loading...".into(),
            StoryState::Disabled => "Unavailable".into(),
            StoryState::Error => "Retry action".into(),
            StoryState::Default => format!("{} ({})", fixture.action_label, self.click_count).into(),
        };
        let is_disabled = self.state == StoryState::Disabled || self.state == StoryState::Loading;
        let stage_width = self.width.width_px();

        div()
            .w(px(stage_width))
            .p(px(20.0))
            .rounded(px(12.0))
            .bg(card_bg)
            .border_1()
            .border_color(card_border)
            .when(self.elevated, |el| el.shadow_md())
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(rsx! {
                <div class="flex items-center justify-between gap-12">
                    <span class="text-lg font-semibold" textColor={title_color}>
                        {fixture.title}
                    </span>
                    <span
                        visible={self.show_badge}
                        class="px-8 py-4 rounded-md text-xs bg-[#0f766e] text-white"
                    >
                        {fixture.badge}
                    </span>
                </div>
            })
            .child(rsx! {
                <p class="text-sm" textColor={muted_color}>
                    {if self.state == StoryState::Error {
                        "Request failed: upstream returned HTTP 503. Check logs and retry."
                    } else {
                        fixture.subtitle
                    }}
                </p>
            })
            .child(
                div()
                    .id("story-primary-action")
                    .px(px(14.0))
                    .py(px(8.0))
                    .rounded(px(8.0))
                    .bg(action_bg)
                    .text_color(rgb(0xffffff))
                    .text_sm()
                    .when(!is_disabled, |el| {
                        el.cursor_pointer().on_click(rsx_listener!(
                            cx,
                            notify,
                            |view, _, _window, _| {
                                view.click_count += 1;
                            }
                        ))
                    })
                    .child(action_text),
            )
    }
}

impl Render for StoriesWorkbench {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = self.theme == StoryTheme::Dark;
        let root_bg = if dark { rgb(0x09090b) } else { rgb(0xf4f4f5) };
        let panel_bg = if dark { rgb(0x18181b) } else { rgb(0xffffff) };
        let fg = if dark { rgb(0xf4f4f5) } else { rgb(0x18181b) };

        div()
            .size_full()
            .bg(root_bg)
            .text_color(fg)
            .flex()
            .flex_col()
            .gap(px(16.0))
            .p(px(20.0))
            .child(
                div()
                    .p(px(12.0))
                    .rounded(px(10.0))
                    .bg(panel_bg)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(12.0))
                    .child(rsx! {
                        <div class="flex gap-6">
                            {for (idx, item) in FIXTURES.iter().enumerate() {
                                <button
                                    id={SharedString::from(format!("fixture-{}", item.id))}
                                    key={item.id}
                                    class={if self.selected_fixture == idx {
                                        "px-10 py-6 rounded-md bg-teal-700 text-white text-xs cursor-pointer"
                                    } else {
                                        "px-10 py-6 rounded-md bg-zinc-700 text-zinc-200 text-xs cursor-pointer"
                                    }}
                                    onClick={rsx_listener!(cx, notify, move |view, _, _window, _| {
                                        view.selected_fixture = idx;
                                    })}
                                >
                                    {item.title}
                                </button>
                            }}
                        </div>
                    })
                    .child(rsx! {
                        <div class="flex gap-6">
                            {for st in StoryState::ALL {
                                <button
                                    id={SharedString::from(format!("state-{}", st.label()))}
                                    key={st.label()}
                                    class={if self.state == st {
                                        "px-8 py-6 rounded-md bg-sky-700 text-white text-xs cursor-pointer"
                                    } else {
                                        "px-8 py-6 rounded-md bg-zinc-700 text-zinc-200 text-xs cursor-pointer"
                                    }}
                                    onClick={rsx_listener!(cx, notify, move |view, _, _window, _| {
                                        view.state = st;
                                    })}
                                >
                                    {st.label()}
                                </button>
                            }}
                        </div>
                    })
                    .child(rsx! {
                        <div class="flex gap-6">
                            {for wp in WidthPreset::ALL {
                                <button
                                    id={SharedString::from(format!("width-{}", wp.label()))}
                                    key={wp.label()}
                                    class={if self.width == wp {
                                        "px-8 py-6 rounded-md bg-indigo-700 text-white text-xs cursor-pointer"
                                    } else {
                                        "px-8 py-6 rounded-md bg-zinc-700 text-zinc-200 text-xs cursor-pointer"
                                    }}
                                    onClick={rsx_listener!(cx, notify, move |view, _, _window, _| {
                                        view.width = wp;
                                    })}
                                >
                                    {wp.label()}
                                </button>
                            }}
                        </div>
                    })
                    .child(rsx! {
                        <button
                            id="toggle-theme"
                            class="px-10 py-6 rounded-md bg-amber-700 text-white text-xs cursor-pointer"
                            onClick={rsx_listener!(cx, notify, |view, _, _window, _| {
                                view.theme = match view.theme {
                                    StoryTheme::Light => StoryTheme::Dark,
                                    StoryTheme::Dark => StoryTheme::Light,
                                };
                            })}
                        >
                            {format!("Theme: {}", self.theme.label())}
                        </button>
                    })
                    .child(rsx! {
                        <button
                            id="toggle-badge"
                            class="px-10 py-6 rounded-md bg-zinc-700 text-white text-xs cursor-pointer"
                            onClick={rsx_listener!(cx, notify, |view, _, _window, _| {
                                view.show_badge = !view.show_badge;
                            })}
                        >
                            {if self.show_badge { "Badge: On" } else { "Badge: Off" }}
                        </button>
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.render_preview_card(cx)),
            )
    }
}

fn main() {
    common::run(
        |cx| common::window(cx, "Stories Workbench · GPUI-RSX", 1120.0, 680.0),
        |_| StoriesWorkbench::default(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stories_workbench_defaults_and_presets_cover_all_states() {
        let wb = StoriesWorkbench::default();
        assert_eq!(wb.fixture().id, "deploy-card");
        assert_eq!(StoryState::ALL.len(), 4);
        assert_eq!(WidthPreset::ALL.len(), 3);
        assert!(WidthPreset::Compact.width_px() < WidthPreset::Medium.width_px());
        assert!(WidthPreset::Medium.width_px() < WidthPreset::Wide.width_px());
    }
}
