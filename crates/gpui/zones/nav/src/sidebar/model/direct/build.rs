use selixyyap_core::{
    application::{AppState, DmScreen},
    chat::ChatRoom,
    i18n::tr,
};
use selixyyap_nav::list_directs;

use super::{room::direct, top::TopKind};
use crate::sidebar::model::Line;

pub(crate) fn direct_lines(state: &AppState) -> Vec<Line> {
    let pending_incoming = state
        .friend_requests
        .iter()
        .filter(|request| request.incoming && !request.spam)
        .count() as u64;
    let friends_badge = (pending_incoming > 0).then_some(pending_incoming);
    let on_contacts = state.dm_screen == Some(DmScreen::Contacts);

    let mut lines = vec![
        Line::top(
            TopKind::Friends,
            tr("profile.look.friends"),
            friends_badge,
            on_contacts,
        ),
        Line::top(TopKind::Nitro, tr("sidebar.home.your_nitro"), None, false),
        Line::top(TopKind::Shop, tr("common.shop"), None, false),
        Line::top(TopKind::Quests, tr("sidebar.home.quests"), None, false),
        Line::DmHeading,
    ];

    let mut listed: Vec<&ChatRoom> = state.rooms_in_scope(false).collect();
    list_directs(&mut listed, &[]);
    if listed.is_empty() {
        let empty = tr("sidebar.rows.no_direct_messages_yet_existing_dms_appe");
        lines.push(Line::Empty(empty));
        return lines;
    }
    lines.extend(
        listed
            .into_iter()
            .map(|room| Line::Direct(Box::new(direct(state, room)))),
    );
    lines
}
