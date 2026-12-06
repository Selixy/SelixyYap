use std::collections::HashMap;

use selixyyap_core::{
    application::AppState,
    discord::{self, DiscordRoute},
};
use selixyyap_markdown::{
    Piece::{self, Icon, Text},
    PlaceIcon,
    Placed,
};

pub struct PlaceNames {
    pub(super) rooms: HashMap<String, String>,
    pub(super) servers: HashMap<String, String>,
    pub(super) current: Option<String>,
    pub(super) unknown: String,
}

impl PlaceNames {
    pub fn of(state: &AppState, unknown: &str) -> Self {
        Self {
            rooms: state
                .rooms
                .iter()
                .map(|room| (room.id.clone(), room.name.clone()))
                .collect(),
            servers: state
                .servers
                .iter()
                .map(|server| (server.id.clone(), server.name.clone()))
                .collect(),
            current: state
                .selected
                .as_deref()
                .and_then(discord::parse_room)
                .map(|(guild, _)| guild.to_owned()),
            unknown: unknown.to_lowercase(),
        }
    }

    pub fn label(&self, link: &str) -> Option<Placed> {
        let (guild, channel, message) = match discord::discord_route(link)? {
            DiscordRoute::Channel { guild, channel } => (guild, channel, false),
            DiscordRoute::Message { guild, channel, .. } => (guild, channel, true),
            _ => return None,
        };
        let server = self
            .servers
            .get(&discord::server_id(&guild))
            .filter(|_| self.current.as_deref() != Some(guild.as_str()));
        let Some(name) = self.rooms.get(&discord::room_id(&guild, &channel)) else {
            return Some(Placed {
                pieces: in_server(server, channel_of(&self.unknown)),
                italic: true,
            });
        };
        let pieces = match (guild == discord::DM_GUILD, server, message) {
            (true, _, _) => in_server(Some(name), vec![Icon(PlaceIcon::Message)]),
            (false, None, true) => [
                channel_of(name),
                vec![
                    Icon(PlaceIcon::Chevron),
                    Icon(PlaceIcon::Message),
                ],
            ]
            .concat(),
            (false, None, false) => channel_of(name),
            (false, Some(server), true) => in_server(Some(server), vec![Icon(PlaceIcon::Message)]),
            (false, Some(server), false) => in_server(Some(server), channel_of(name)),
        };
        Some(Placed {
            pieces,
            italic: false,
        })
    }
}

fn channel_of(name: &str) -> Vec<Piece> {
    vec![
        Icon(PlaceIcon::Channel),
        Text(name.to_owned()),
    ]
}

fn in_server(server: Option<&String>, pieces: Vec<Piece>) -> Vec<Piece> {
    match server {
        Some(server) => [
            vec![
                Text(server.clone()),
                Icon(PlaceIcon::Chevron),
            ],
            pieces,
        ]
        .concat(),
        None => pieces,
    }
}
