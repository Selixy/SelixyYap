use gpui::{App, Entity, Window};
use selixyyap_core::application::Action;
use selixyyap_gpui_session::Session;

pub fn send(
    session: &Entity<Session>,
    action: impl Fn() -> Action + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let session = session.clone();
    move |_, cx| {
        session.update(cx, |session, cx| session.dispatch(action(), cx));
    }
}
