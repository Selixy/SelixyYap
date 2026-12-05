use crate::application::AppState;

use selixyyap_model::chat::ChatServer;

pub const LINK: &str = "selixyyap:emoji/";

pub fn unicode_link(emoji: &str) -> String {
    let points: Vec<String> = emoji
        .chars()
        .map(|character| format!("{:x}", character as u32))
        .collect();
    format!("{LINK}{}", points.join("-"))
}

pub fn custom_link(id: &str) -> String {
    format!("{LINK}c/{id}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Unicode(String),
    Custom(String),
}

impl Target {
    pub fn custom(&self) -> Option<&str> {
        match self {
            Self::Custom(id) => Some(id),
            Self::Unicode(_) => None,
        }
    }
}

pub fn target(link: &str) -> Option<Target> {
    let found = link.strip_prefix(LINK)?;
    if let Some(id) = found.strip_prefix("c/") {
        return (!id.is_empty()).then(|| Target::Custom(id.to_owned()));
    }
    let emoji: Option<String> = found
        .split('-')
        .map(|point| u32::from_str_radix(point, 16).ok().and_then(char::from_u32))
        .collect();
    emoji.filter(|emoji| !emoji.is_empty()).map(Target::Unicode)
}

pub const DEFAULT_EMOJI: &str = "This is a default emoji. It can be used anywhere.";
pub const SERVER_EMOJI: &str = "This emoji is from one of your servers.";
pub const OTHER_EMOJI: &str = "Invite-Only Server";
pub const DEFAULT_STICKER: &str = "This is a default sticker. It can be used anywhere.";
pub const SERVER_STICKER: &str = "This sticker is from one of your servers.";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Card {
    pub name: String,
    pub description: &'static str,
    pub picture: Option<String>,
    pub animated: bool,
    pub server: Option<CardServer>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardServer {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub online: String,
    pub note: &'static str,
}

impl CardServer {
    pub fn counts(&self) -> String {
        match (self.online.is_empty(), self.note.is_empty()) {
            (false, false) => format!("{} · {}", self.online, self.note),
            _ => format!("{}{}", self.online, self.note),
        }
    }
}

const DISCOVERABLE: &str = "Discoverable Server";

pub fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.char_indices() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

pub fn emoji(target: &Target, server: Option<&ChatServer>, state: &AppState) -> Card {
    let id = match target {
        Target::Unicode(emoji) => {
            return Card {
                name: super::shortcode(emoji),
                description: DEFAULT_EMOJI,
                ..Card::default()
            };
        }
        Target::Custom(id) => id,
    };
    let listed = state
        .messages
        .iter()
        .chain(state.aside.iter().flat_map(|aside| aside.messages.iter()))
        .flat_map(|message| &message.emoji)
        .find(|emoji| &emoji.id == id);
    let server = server.filter(|server| !server.unavailable);
    let server = server.map(|server| {
        let preview = state.server_previews.get(&server.id);
        let discoverable = server.community || preview.is_some_and(|preview| preview.discoverable);
        card_server(server, preview, discoverable)
    });
    Card {
        name: listed.map_or_else(String::new, |emoji| emoji.text.clone()),
        description: if server.is_some() {
            SERVER_EMOJI
        } else {
            OTHER_EMOJI
        },
        picture: listed.map(|emoji| emoji.picture.clone()),
        animated: listed.is_some_and(|emoji| emoji.animated),
        server,
    }
}

fn sticker_id(url: &str) -> Option<&str> {
    let name = url.rsplit('/').next()?;
    name.split(['.', '?']).next().filter(|id| !id.is_empty())
}

pub fn sticker(state: &AppState, item: &str, index: usize) -> Option<Card> {
    let attachment = state.message(item)?.attachments.get(index)?;
    let url = attachment.url.as_deref().unwrap_or_default();
    let server = sticker_id(url)
        .and_then(|id| {
            state
                .stickers
                .servers
                .iter()
                .find(|server| server.stickers.iter().any(|sticker| sticker.id == id))
        })
        .and_then(|server| {
            let id = crate::discord::server_id(&server.id);
            state.servers.iter().find(|known| known.id == id)
        });
    let server = server.map(|server| {
        let preview = state.server_previews.get(&server.id);
        let discoverable = preview.map_or(server.community, |preview| preview.discoverable);
        card_server(server, preview, discoverable)
    });
    Some(Card {
        name: attachment.name.clone(),
        description: if server.is_some() {
            SERVER_STICKER
        } else {
            DEFAULT_STICKER
        },
        picture: (!url.is_empty()).then(|| url.to_owned()),
        animated: false,
        server,
    })
}

fn card_server(
    server: &ChatServer,
    preview: Option<&selixyyap_model::chat::ServerPreview>,
    discoverable: bool,
) -> CardServer {
    CardServer {
        id: server.id.clone(),
        name: server.name.clone(),
        icon: server.icon.clone(),
        online: preview
            .and_then(|preview| preview.online)
            .map_or_else(String::new, |online| format!("{} Online", grouped(online))),
        note: if discoverable { DISCOVERABLE } else { "" },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_read_back_as_they_were_written() {
        assert_eq!(unicode_link("😭"), "selixyyap:emoji/1f62d");
        assert_eq!(
            target(&unicode_link("👍🏽")),
            Some(Target::Unicode("👍🏽".into()))
        );
        assert_eq!(
            target(&custom_link("42")),
            Some(Target::Custom("42".into()))
        );
        assert_eq!(target("selixyyap:emoji/c/"), None);
        assert_eq!(target("https://example.com"), None);
    }

    #[test]
    fn counts_join_with_a_dot_only_when_both_are_there() {
        let mut server = CardServer {
            online: "12 Online".into(),
            note: DISCOVERABLE,
            ..CardServer::default()
        };
        assert_eq!(server.counts(), "12 Online · Discoverable Server");
        server.note = "";
        assert_eq!(server.counts(), "12 Online");
        server.online.clear();
        assert_eq!(server.counts(), "");
        assert_eq!(grouped(3999), "3,999");
        assert_eq!(grouped(1_234_567), "1,234,567");
    }
}
