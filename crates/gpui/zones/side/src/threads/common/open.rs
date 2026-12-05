use gpui::{App, ClickEvent, Entity, SharedString, Window};
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::dwell;
use selixyyap_gpui_session::Session;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Opens {
    Beside,
    InPlace,
}

pub fn opening(
    session: &Entity<Session>,
    room: String,
    opens: Opens,
    after: Option<fn() -> Action>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let session = session.clone();
    move |event, _, cx| {
        let room = room.clone();
        let in_place = (opens == Opens::InPlace) != event.modifiers().shift;
        let action = if in_place {
            Action::Open(room)
        } else {
            Action::OpenAside(room)
        };
        session.update(cx, |session, cx| {
            session.dispatch(action, cx);
            if let Some(after) = after {
                session.dispatch(after(), cx);
            }
        });
    }
}

pub fn prefetching(
    session: &Entity<Session>,
    room: String,
) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    let session = session.clone();
    move |over, _, cx| {
        let (session, room) = (session.clone(), room.clone());
        dwell(cx, SharedString::from(room.clone()), *over, move |cx| {
            session.update(cx, |session, cx| {
                session.dispatch(Action::PrefetchHistory(room), cx);
            });
        });
    }
}
