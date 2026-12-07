use selixyyap_core::{
    application::{AppState, Compose},
    chat::ChatRoom,
    clock,
    i18n::{self, tr},
    network::Network,
};

use super::view::{Banner, Mode};

pub(super) fn mode(state: &AppState, room: &ChatRoom) -> Mode {
    let discord = room.network == Network::Discord;
    if !state.shows_text() || room.forum {
        Mode::Hidden
    } else if room.request {
        let key = if room.category == selixyyap_core::discord::SPAM {
            tr("composer.discord_thinks_may_be_spam")
        } else {
            tr("composer.wants_to_message_you")
        };
        Mode::Request(i18n::fill(key, &[&room.name]))
    } else if let Some(until) = room.timed_out_until.filter(|_| discord) {
        let now = clock::now_ms() / 1000;
        let end = clock::sent(until / 1000, now, false, false);
        let key = tr("composer.you_re_timed_out_in_this_server_until");
        Mode::Closed(i18n::fill(key, &[&end]))
    } else if state.preview || state.writable(room) {
        Mode::Writing
    } else if discord && !state.discord_online {
        Mode::Closed(tr("composer.discord_is_disconnected_selixyyap_is_rec").into())
    } else {
        Mode::Closed(tr("composer.you_do_not_have_permission_to_send_messa").into())
    }
}

pub(super) fn banner(state: &AppState) -> Option<Banner> {
    state.compose().map(
        |Compose::Reply {
             author, body, ping, ..
         }| Banner::Reply {
            author: author.clone(),
            line: body.lines().next().unwrap_or_default().to_owned(),
            ping: *ping,
        },
    )
}

pub(super) fn placeholder(room: &ChatRoom, banner: &Option<Banner>) -> String {
    if matches!(banner, Some(Banner::Reply { .. })) {
        return tr("common.write_a_reply").to_owned();
    }
    let key = if room.direct && room.person.is_some() {
        tr("common.message_2")
    } else if !room.direct && room.parent.is_none() {
        tr("composer.message")
    } else {
        tr("common.message_3")
    };
    i18n::fill(key, &[&room.name])
}
