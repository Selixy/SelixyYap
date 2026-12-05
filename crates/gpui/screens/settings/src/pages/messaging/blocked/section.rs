use gpui::AnyElement;
use selixyyap_core::{application::Action, chat::RelationshipChange, i18n::tr};

use super::people::{Group, Person, group};
use crate::common::{Ui, page_section_about};

fn blocked(ui: Ui<'_>) -> Vec<Person> {
    ui.handle
        .session()
        .read(ui.cx)
        .state()
        .discord_blocked
        .iter()
        .map(|person| Person {
            id: person.id.clone(),
            name: person.name.clone(),
            username: person.username.clone(),
            avatar: person.avatar.clone(),
        })
        .collect()
}

fn ignored(ui: Ui<'_>) -> Vec<Person> {
    let state = ui.handle.session().read(ui.cx).state();
    let names = state.discord_names.as_ref().map(|names| names.read());
    state
        .discord_ignored
        .iter()
        .map(|id| Person {
            id: id.clone(),
            name: names
                .as_ref()
                .and_then(|names| names.name("", id).map(str::to_owned))
                .unwrap_or_else(|| id.clone()),
            username: names
                .as_ref()
                .and_then(|names| names.username(id).map(str::to_owned)),
            avatar: names.as_ref().map(|names| names.avatar(None, id)),
        })
        .collect()
}

pub(crate) fn blocked_section(ui: Ui<'_>) -> AnyElement {
    let change = |change: RelationshipChange| {
        move |user: String| Action::ChangeRelationship {
            user,
            change,
            location: "ContextMenu",
        }
    };
    let mut rows = Vec::new();
    for (id, title, undo, people, change) in [
        (
            "blocked",
            tr("settings.blocked.blocked_accounts"),
            tr("common.unblock"),
            blocked(ui),
            change(RelationshipChange::Unblock),
        ),
        (
            "ignored",
            tr("settings.blocked.ignored_accounts"),
            tr("settings.blocked.unignore"),
            ignored(ui),
            change(RelationshipChange::Unignore),
        ),
    ] {
        if !people.is_empty() {
            rows.push(group(
                ui,
                Group {
                    id,
                    title,
                    undo,
                    people,
                },
                change,
            ));
        }
    }
    page_section_about(
        ui,
        tr("settings.blocked.ignore_block"),
        tr("settings.blocked.guide"),
        rows,
    )
}
