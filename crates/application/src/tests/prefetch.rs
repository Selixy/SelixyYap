use super::*;
use selixyyap_model::network::Network;

fn discord_room(channel: &str, change: impl FnOnce(&mut ChatRoom)) -> Arc<ChatRoom> {
    let mut room = (*connected().state.rooms[1]).clone();
    room.thread_owner = None;
    room.network = Network::Discord;
    room.id = selixyyap_protocol_discord::discord::room_id("10", channel);
    change(&mut room);
    Arc::new(room)
}

fn online() -> Application {
    let mut app = connected();
    app.state.discord_online = true;
    app.state.rooms = vec![
        discord_room("1", |_| {}),
        discord_room("2", |_| {}),
        discord_room("3", |room| room.forum = true),
        discord_room("4", |room| room.locked = true),
        discord_room("5", |room| room.voice = true),
    ];
    app.state.servers = vec![Arc::new(ChatServer {
        id: "10".into(),
        channels: app.state.rooms.iter().map(|room| room.id.clone()).collect(),
        ..Default::default()
    })];
    app
}

fn asked(effects: &[Effect]) -> Option<&str> {
    match effects {
        [Effect::Backend(Command::Discord(DiscordCommand::PrefetchHistory(room)))] => Some(room),
        _ => None,
    }
}

#[test]
fn a_room_asks_for_its_newest_messages_unless_it_has_none_to_show() {
    let mut app = online();
    let ids: Vec<String> = app.state.rooms.iter().map(|room| room.id.clone()).collect();
    let (open, other) = (ids[0].clone(), ids[1].clone());
    app.state.selected = Some(open.clone());
    assert!(app.dispatch(Action::PrefetchHistory(open)).is_empty());
    let effects = app.dispatch(Action::PrefetchHistory(other.clone()));
    assert_eq!(asked(&effects), Some(other.as_str()));
    for room in &ids[2..] {
        let room = room.clone();
        assert!(app.dispatch(Action::PrefetchHistory(room)).is_empty());
    }
    assert!(
        app.dispatch(Action::PrefetchHistory("nowhere".into()))
            .is_empty()
    );
    app.state.discord_online = false;
    assert!(app.dispatch(Action::PrefetchHistory(other)).is_empty());
}

#[test]
fn a_server_asks_for_the_channel_that_opens_with_it() {
    let mut app = online();
    let first = app.state.rooms[0].id.clone();
    let effects = app.dispatch(Action::PrefetchServer("10".into()));
    assert_eq!(asked(&effects), Some(first.as_str()));
    let kept = app.state.rooms[1].id.clone();
    app.last_selected
        .insert(Navigation::Server("10".into()), kept.clone());
    let effects = app.dispatch(Action::PrefetchServer("10".into()));
    assert_eq!(asked(&effects), Some(kept.as_str()));
    assert!(app.dispatch(Action::PrefetchServer("11".into())).is_empty());
}
