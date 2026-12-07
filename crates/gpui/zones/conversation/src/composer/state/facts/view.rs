use selixyyap_core::{application::Application, i18n::tr, network::Network};
use selixyyap_suggest::command_placeholder;

use super::{
    edited::{edited, edited_here_or_aside},
    read::{banner, mode, placeholder},
};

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
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(in crate::composer) struct Facts {
    pub room: Option<String>,
    pub edited: Option<String>,
    pub mode: Mode,
    pub banner: Option<Banner>,
    pub placeholder: String,
    pub typing: String,
    pub typing_marks: Vec<String>,
    pub attach: bool,
    pub gift: bool,
    pub gifs: bool,
    pub stickers: bool,
    pub threads: bool,
    pub polls: bool,
    pub apps: bool,
}

impl Facts {
    pub(in crate::composer) fn inline(app: &Application) -> Self {
        let edited = edited_here_or_aside(&app.state);
        Self {
            room: app.state.selected.clone(),
            mode: match edited {
                Some(_) => Mode::Writing,
                None => Mode::Hidden,
            },
            edited,
            ..Self::default()
        }
    }

    pub(in crate::composer) fn of(app: &Application) -> Self {
        let state = &app.state;
        let room = state.selected_room();
        let banner = banner(state);
        let command = command_placeholder(state);
        Self {
            room: state.selected.clone(),
            edited: edited(state),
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
            gift: state.can_pick_gifs(),
            gifs: state.can_pick_gifs(),
            stickers: state.can_pick_stickers(),
            threads: app.can_start_threads(),
            polls: app.can_create_polls(),
            apps: state.command_draft().is_none()
                && room.is_some_and(|room| room.network == Network::Discord),
        }
    }
}
