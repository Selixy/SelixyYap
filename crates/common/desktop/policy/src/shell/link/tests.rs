use selixyyap_markdown::{
    Piece::{Icon, Text},
    Placed,
};

use super::PlaceNames;

fn names() -> PlaceNames {
    PlaceNames {
        rooms: [
            ("discord:10:11".to_owned(), "general".to_owned()),
            ("discord:20:21".to_owned(), "staff".to_owned()),
            ("discord:@me:31".to_owned(), "Ana".to_owned()),
        ]
        .into(),
        servers: [
            ("discord:10".to_owned(), "Home".to_owned()),
            ("discord:20".to_owned(), "Away".to_owned()),
        ]
        .into(),
        current: Some("10".to_owned()),
        unknown: "inconnu".to_owned(),
    }
}

fn shown(link: &str) -> Option<(String, bool)> {
    names()
        .label(link)
        .map(|Placed { pieces, italic }| {
            let text = pieces
                .into_iter()
                .map(|piece| match piece {
                    Text(text) => text,
                    Icon(icon) => icon.copy().to_owned(),
                })
                .collect();
            (text, italic)
        })
}

#[test]
fn links_in_the_open_server_show_the_channel() {
    let channel = shown("https://discord.com/channels/10/11");
    assert_eq!(channel, Some(("#general".to_owned(), false)));
    let message = shown("https://ptb.discord.com/channels/10/11/12");
    assert_eq!(message, Some(("#general › 💬".to_owned(), false)));
}

#[test]
fn links_to_another_server_show_the_server() {
    let channel = shown("https://discordapp.com/channels/20/21");
    assert_eq!(channel, Some(("Away › #staff".to_owned(), false)));
    let message = shown("https://canary.discord.com/channels/20/21/22");
    assert_eq!(message, Some(("Away › 💬".to_owned(), false)));
    let private = shown("https://discord.com/channels/@me/31/32");
    assert_eq!(private, Some(("Ana › 💬".to_owned(), false)));
}

#[test]
fn unknown_channels_show_in_italics() {
    let here = shown("https://discord.com/channels/10/99/1");
    assert_eq!(here, Some(("#inconnu".to_owned(), true)));
    let away = shown("https://discord.com/channels/20/99");
    assert_eq!(away, Some(("Away › #inconnu".to_owned(), true)));
    assert_eq!(shown("https://discord.com/channels/10"), None);
    assert_eq!(shown("https://example.com/channels/10/11"), None);
}
