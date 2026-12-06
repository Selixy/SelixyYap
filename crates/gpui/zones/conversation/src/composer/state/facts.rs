use selixyyap_core::{
    application::{AppState, Application, Compose},
    chat::ChatRoom,
    clock,
    i18n::{self, tr},
    network::Network,
};
use selixyyap_suggest::command_placeholder;

use crate::conversation::common::editing;

#[derive(Clone, Default, PartialEq, Eq)]
pub(in crate::composer) enum Mode {
    #[default]
    Hidden,
    Writing,
    Closed(String),
    Request(String),
}

#[derive(Clone, PartialEq, Eq)]
pub(in crate::composer) enum Banner {
    Reply {
        author: String,
        line: String,
        ping: bool,
    },
    Edit,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(in crate::composer) struct Facts {
    pub room: Option<String>,
    pub mode: Mode,
    pub banner: Option<Banner>,
    pub placeholder: String,
    pub typing: String,
    pub typing_marks: Vec<String>,
    pub attach: bool,
    pub gifs: bool,
    pub stickers: bool,
    pub threads: bool,
    pub polls: bool,
    pub apps: bool,
}

impl Facts {
    pub(in crate::composer) fn of(app: &Application) -> Self {
        let state = &app.state;
        let room = state.selected_room();
        let banner = banner(state);
        let editing = banner == Some(Banner::Edit);
        let command = command_placeholder(state).filter(|_| !editing);
        Self {
            room: state.selected.clone(),
            mode: room.map_or_else(
                || Mode::Closed(tr("composer.choose_a_dm_or_server_channel_to_write_a").into()),
                |room| mode(state, room),
            ),
            placeholder: command.unwrap_or_else(|| {
                room.map_or_else(String::new, |room| placeholder(room, &banner))
            }),
            banner,
            typing: state.typing_line(),
            typing_marks: state.typing_marks(),
            attach: state.can_attach(),
            gifs: !editing && state.can_pick_gifs(),
            stickers: !editing && state.can_pick_stickers(),
            threads: app.can_start_threads(),
            polls: app.can_create_polls(),
            apps: !editing
                && state.command_draft().is_none()
                && state.draft().is_empty()
                && room.is_some_and(|room| room.network == Network::Discord),
        }
    }
}

fn mode(state: &AppState, room: &ChatRoom) -> Mode {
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

fn banner(state: &AppState) -> Option<Banner> {
    if editing(state) {
        return Some(Banner::Edit);
    }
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

fn placeholder(room: &ChatRoom, banner: &Option<Banner>) -> String {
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
