use gpui::{App, Entity, Window};
use selixyyap_desktop_policy::MIN_WINDOW;
use selixyyap_gpui_session::Session;

pub fn follow_bounds(session: &Entity<Session>, window: &mut Window, cx: &mut App) {
    if window.is_fullscreen() {
        return;
    }
    let size = window.viewport_size();
    let (width, height) = (f32::from(size.width), f32::from(size.height));
    if width < MIN_WINDOW.0 || height < MIN_WINDOW.1 {
        return;
    }
    let position = position(window);
    let maximized = window.is_maximized();
    session.update(cx, |session, _| {
        session.keep_placement((width, height), position, maximized);
    });
}

pub fn put_kept(session: &Entity<Session>, window: &mut Window, cx: &mut App) {
    #[cfg(windows)]
    if let Some(at) = session
        .read(cx)
        .layout()
        .placement
        .and_then(|kept| kept.position)
        && let Some(hwnd) = hwnd(window)
    {
        selixyyap_desktop_window::put(hwnd as _, at);
    }
    #[cfg(not(windows))]
    let _ = (session, window, cx);
}

fn position(window: &Window) -> Option<[i32; 2]> {
    #[cfg(windows)]
    {
        selixyyap_desktop_window::read(hwnd(window)? as _)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        None
    }
}

#[cfg(windows)]
fn hwnd(window: &Window) -> Option<isize> {
    let handle = raw_window_handle::HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        raw_window_handle::RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}
