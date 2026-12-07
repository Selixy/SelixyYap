// The clicks a menu entry sends to the core.
use gpui::{App, ClickEvent, Entity, Window};
use selixyyap_core::{
    application::{Action, MenuChoice},
    chat::{Muting, NotificationChange},
};
use selixyyap_gpui_session::Session;

use crate::common::menu::act::{dispatch, perform};

pub(super) type Make = fn(&str, NotificationChange) -> Action;
pub(super) type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

pub(super) fn notify(place: &str, change: NotificationChange) -> Action {
    Action::ChangeNotifications {
        place: place.to_owned(),
        change,
    }
}

pub(super) fn direct_mute(place: &str, change: NotificationChange) -> Action {
    let muting = match change {
        NotificationChange::Mute(muting) => muting,
        _ => Muting::Off,
    };
    Action::MuteDm {
        room: place.to_owned(),
        muting,
    }
}

pub(super) fn send(session: &Entity<Session>, action: impl Fn() -> Action + 'static) -> Click {
    let session = session.clone();
    Box::new(move |_, _, cx| dispatch(&session, action(), cx))
}

pub(super) fn changing(
    session: &Entity<Session>,
    place: &str,
    change: NotificationChange,
    make: Make,
) -> Click {
    let place = place.to_owned();
    send(session, move || make(&place, change))
}

pub(super) fn performing(session: &Entity<Session>, place: &str, choice: MenuChoice) -> Click {
    let (session, place) = (session.clone(), place.to_owned());
    Box::new(move |_, _, cx| perform(&session, &place, choice, cx))
}
