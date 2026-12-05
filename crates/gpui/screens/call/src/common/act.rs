use gpui::{App, Entity};
use selixyyap_core::{application::Action, voice::Command};
use selixyyap_gpui_session::Session;

pub(crate) fn dispatch(session: &Entity<Session>, action: Action, cx: &mut App) {
    session.update(cx, |session, cx| session.dispatch(action, cx));
}

pub(crate) fn command(session: &Entity<Session>, command: Command, cx: &mut App) {
    dispatch(session, Action::Voice(command), cx);
}
