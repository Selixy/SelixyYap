use gpui::{App, Entity, Pixels, Window, px};
use selixyyap_gpui_kit::metrics;
use selixyyap_gpui_session::Session;

pub fn dismissing(
    session: &Entity<Session>,
    top: Pixels,
    close: impl Fn(&mut Window, &mut App) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let session = session.clone();
    move |window, cx| {
        let height = window.mouse_position().y;
        let in_header = height > top && height <= top + px(metrics::HEADER_HEIGHT);
        if !in_header && session.read(cx).state().profile.is_none() {
            close(window, cx);
        }
    }
}
