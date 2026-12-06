use selixyyap_core::{
    application::{Action, AppState, Navigation},
    discord::{self, DiscordRoute},
};

pub enum Routed {
    Send(Action),
    Person(String),
}

pub fn link_ready(state: &AppState) -> bool {
    state.discord_online && !state.dialog_open()
}

pub fn route_link(state: &AppState, link: &str) -> Option<Routed> {
    let route = discord::discord_route(selixyyap_core::links::masked(link).unwrap_or(link))
        .filter(|route| state.opens_discord_route(route))?;
    Some(Routed::Send(match route {
        DiscordRoute::Invite { code } => Action::OpenInviteLink(code),
        DiscordRoute::DirectMessages => Action::Navigate(Navigation::DirectMessages),
        DiscordRoute::Server { guild } => {
            Action::Navigate(Navigation::Server(discord::server_id(&guild)))
        }
        DiscordRoute::Channel { guild, channel } => {
            Action::Open(discord::room_id(&guild, &channel))
        }
        DiscordRoute::Message {
            guild,
            channel,
            message,
        } => Action::JumpInRoom {
            room: discord::room_id(&guild, &channel),
            item: format!("d:{message}"),
        },
        DiscordRoute::User { user } => return Some(Routed::Person(user)),
        DiscordRoute::Authorize { query } => Action::OpenOAuthLink(query),
        DiscordRoute::Gift { code } => Action::OpenGiftLink(code),
        DiscordRoute::Event { guild, event } => Action::OpenEventLink { guild, event },
    }))
}
