//! Test helpers shared by the demo integration tests and the incident console's unit tests.

/// Opens a Kit window and runs the test executor until GPUI Kit 0.13's asynchronous
/// `gpui::open_window` task has finished.
pub fn open_window<V: gpui::Render>(
    cx: &mut gpui::TestAppContext,
    options: gpui::WindowOptions,
    build: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> gpui::Entity<V> + 'static,
) -> (gpui::AnyWindowHandle, gpui::Entity<V>) {
    use std::{
        future::Future as _,
        task::{Context, Poll, Waker},
    };
    let opening = cx.update(|cx| gpui::open_window(options, cx, build));
    cx.run_until_parked();
    let mut opening = std::pin::pin!(opening);
    match opening
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(window) => window.expect("failed to open test window"),
        Poll::Pending => panic!("opening the test window did not finish after the executor parked"),
    }
}
