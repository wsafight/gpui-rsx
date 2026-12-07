use gpui::*;

pub(crate) fn window(cx: &App, title: &'static str, width: f32, height: f32) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(width), px(height)),
            cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            ..TitlebarOptions::default()
        }),
        window_min_size: Some(size(px(640.0), px(420.0))),
        ..WindowOptions::default()
    }
}

/// Exits instead of leaving a windowless process running when the window cannot open.
fn quit_if_window_fails<T: 'static>(opening: Task<Result<T>>, cx: &App) {
    cx.spawn(async move |cx| {
        if let Err(error) = opening.await {
            eprintln!("failed to open demo window: {error:#}");
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
}

pub(crate) fn run<V, Options, Build>(options: Options, build: Build)
where
    V: Render + 'static,
    Options: FnOnce(&mut App) -> WindowOptions + 'static,
    Build: FnOnce(&mut Context<V>) -> V + 'static,
{
    application()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
            gpui::init(cx);
            let window_options = options(cx);
            let opening = gpui::open_window(window_options, cx, |_, cx| cx.new(build));
            quit_if_window_fails(opening, cx);
            cx.activate(true);
        });
}
