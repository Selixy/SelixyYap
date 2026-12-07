use selixyyap_core::{
    application::{Application, MUTE_TIMES},
    chat::{NotificationChange, NotifyLevel},
};
use selixyyap_notify::{inherited_name, level_name, muting_name};

use super::{Scope, names_level};

pub(crate) struct Choice {
    pub(crate) label: String,
    pub(crate) detail: Option<String>,
    pub(crate) change: NotificationChange,
    pub(crate) current: bool,
}

pub(crate) fn mute_times() -> Vec<Choice> {
    MUTE_TIMES
        .into_iter()
        .map(|muting| Choice {
            label: muting_name(muting),
            detail: None,
            change: NotificationChange::Mute(muting),
            current: false,
        })
        .collect()
}

fn level_of(app: &Application, place: &str, scope: Scope) -> Option<NotifyLevel> {
    let known = match scope {
        Scope::Server | Scope::Header => app.server_notifications(place)?.own,
        _ => app.notifications(place)?,
    };
    Some(known.level.unwrap_or(known.inherited))
}

pub(crate) fn shown_level(app: &Application, place: &str, scope: Scope) -> Option<NotifyLevel> {
    level_of(app, place, scope).filter(|_| names_level(scope))
}

pub(crate) fn levels(app: &Application, place: &str, scope: Scope) -> Vec<Choice> {
    let current = level_of(app, place, scope);
    let own = match scope {
        Scope::Server | Scope::Header => app.server_notifications(place).map(|known| known.own),
        _ => app.notifications(place),
    };
    let filed = app
        .state
        .rooms
        .iter()
        .any(|room| room.id == place && room.category_id.is_some());
    let mut rows = Vec::new();
    if scope != Scope::Server && scope != Scope::Header {
        rows.push(Choice {
            label: inherited_name(scope != Scope::Category && filed).into(),
            detail: own.map(|known| level_name(known.inherited).into()),
            change: NotificationChange::Level(None),
            current: own.is_some_and(|known| known.level.is_none()),
        });
    }
    for level in [
        NotifyLevel::All,
        NotifyLevel::Mentions,
        NotifyLevel::Nothing,
    ] {
        rows.push(Choice {
            label: level_name(level).into(),
            detail: None,
            change: NotificationChange::Level(Some(level)),
            current: own.is_some_and(|known| known.level == Some(level))
                || (scope == Scope::Server && current == Some(level)),
        });
    }
    rows
}

pub(crate) fn muted(app: &Application, place: &str, scope: Scope) -> bool {
    match scope {
        Scope::Server | Scope::Header => app
            .server_notifications(place)
            .is_some_and(|known| known.own.muted),
        _ => app.notifications(place).is_some_and(|known| known.muted),
    }
}
