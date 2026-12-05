use gpui::{
    App, AppContext, Bounds, Entity, WindowBounds, WindowDecorations, WindowHandle, WindowOptions,
    px, size,
};
use selixyyap_desktop_policy::{DEFAULT_WINDOW, MIN_WINDOW, kept_size};
use selixyyap_desktop_window::APP_ID;
use selixyyap_gpui_session::Session;

use crate::system::put_kept;
use crate::window::Shell;

pub fn create(session: &Entity<Session>, cx: &mut App) -> anyhow::Result<WindowHandle<Shell>> {
    let placement = session.read(cx).layout().placement;
    let (width, height) = placement
        .map_or((DEFAULT_WINDOW.0 as f32, DEFAULT_WINDOW.1 as f32), |kept| {
            kept_size(kept, 1.0)
        });
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let window_bounds = if placement.is_some_and(|kept| kept.maximized) {
        WindowBounds::Maximized(bounds)
    } else {
        WindowBounds::Windowed(bounds)
    };
    let options = WindowOptions {
        window_bounds: Some(window_bounds),
        window_min_size: Some(size(px(MIN_WINDOW.0), px(MIN_WINDOW.1))),
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some(APP_ID.to_owned()),
        idle_sleep: true,
        ..Default::default()
    };
    let session = session.clone();
    cx.open_window(options, |window, cx| {
        put_kept(&session, window, cx);
        cx.new(|cx| Shell::new(session, window, cx))
    })
}
