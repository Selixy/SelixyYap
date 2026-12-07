use super::super::*;
use crate::preview::preview_room;
use selixyyap_model::chat::*;

pub(super) fn in_a_channel() -> Application {
    let mut app = Application::default();
    app.state.discord_online = true;
    let room = ChatRoom {
        thread_owner: None,
        id: selixyyap_protocol_discord::discord::room_id("1", "2"),
        ..preview_room("x", "general", false, 3)
    };
    app.state.selected = Some(room.id.clone());
    app.state.rooms = [Arc::new(room)].into();
    app
}

pub(super) fn asks_for_feed(effects: &[Effect]) -> bool {
    effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::Backend(Command::Discord(DiscordCommand::ActivityFeed))
        )
    })
}

pub(super) fn entry(author: &str) -> FeedEntry {
    FeedEntry {
        author: author.into(),
        kind: selixyyap_discord::activity_feed::Kind::Game,
        title: "Factorio".into(),
        picture: None,
        live: true,
        expires_ms: None,
        at_ms: 0,
        hours: None,
        tracks: None,
    }
}
