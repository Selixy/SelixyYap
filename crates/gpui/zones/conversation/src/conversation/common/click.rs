use gpui::{App, ClickEvent, Entity, Window};
use selixyyap_core::application::Action;
use selixyyap_gpui_session::Session;

pub(crate) fn sends(
    session: &Entity<Session>,
    action: impl Fn() -> Action + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let session = session.clone();
    move |_, _, cx| {
        session.update(cx, |session, cx| session.dispatch(action(), cx));
    }
}
