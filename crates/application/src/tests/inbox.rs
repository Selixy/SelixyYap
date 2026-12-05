use super::*;

fn room(id: &str, name: &str, unread: u64, mentions: u64, muted: bool) -> ChatRoom {
    ChatRoom {
        unread,
        mentions,
        muted,
        ..preview_room(id, name, true, 2)
    }
}

#[test]
#[cfg(feature = "discord")]
fn the_inbox_asks_for_mentions_and_lists_them() {
    let mut app = connected();
    assert!(matches!(
        app.dispatch(Action::OpenInbox).as_slice(),
        [Effect::Backend(Command::Discord(
            DiscordCommand::RecentMentions
        ))]
    ));
    assert!(app.state.inbox.as_ref().unwrap().loading);
    let hit = |room: &str, item: &str| chat::SearchHit {
        room: room.into(),
        message: message(item, false),
    };
    app.apply(Event::Mentions {
        result: Ok(vec![
            hit("discord:@me:30", "m:1"),
            hit("discord:10:11", "m:2"),
        ]),
    });
    let inbox = app.state.inbox.as_ref().unwrap();
    assert!(!inbox.loading && inbox.error.is_none());
    let listed: Vec<_> = inbox
        .mentions
        .iter()
        .map(|mention| (mention.room.as_str(), mention.message.item.as_str()))
        .collect();
    assert_eq!(
        listed,
        [("discord:@me:30", "m:1"), ("discord:10:11", "m:2")]
    );

    app.dispatch(Action::InboxTab(InboxTab::Mentions));
    assert_eq!(app.state.inbox.as_ref().unwrap().tab, InboxTab::Mentions);
    app.apply(Event::Mentions {
        result: Err("Discord is busy.".into()),
    });
    let inbox = app.state.inbox.as_ref().unwrap();
    assert_eq!(inbox.error.as_deref(), Some("Discord is busy."));
    assert_eq!(inbox.mentions.len(), 2, "the last list stays up");
}

#[test]
fn a_mention_opens_its_message_and_closes_the_inbox() {
    let mut app = connected();
    app.dispatch(Action::OpenInbox);
    app.dispatch(Action::OpenFromInbox {
        room: "discord:10:11".into(),
        item: Some("m:2".into()),
    });
    assert!(app.state.inbox.is_none());
}

#[test]
fn an_unread_room_opens_and_closes_the_inbox() {
    let mut app = connected();
    app.dispatch(Action::OpenInbox);
    app.dispatch(Action::OpenFromInbox {
        room: "discord:@me:30".into(),
        item: None,
    });
    assert!(app.state.inbox.is_none());
}

#[test]
fn the_unread_list_leaves_out_muted_and_read_rooms() {
    let mut app = connected();
    app.state.rooms = vec![
        Arc::new(room("discord:@me:1", "Bob", 2, 0, false)),
        Arc::new(room("discord:@me:2", "Carol", 2, 0, true)),
        Arc::new(room("discord:@me:3", "Dan", 0, 0, false)),
        Arc::new(room("discord:@me:4", "Eve", 0, 1, true)),
    ];
    let unread: Vec<_> = app
        .state
        .inbox_rooms(false)
        .map(|room| room.name.as_str())
        .collect();
    assert_eq!(unread, ["Bob", "Eve"]);
    let mentions: Vec<_> = app
        .state
        .inbox_rooms(true)
        .map(|room| room.name.as_str())
        .collect();
    assert_eq!(mentions, ["Eve"]);
}

#[test]
#[cfg(feature = "discord")]
fn a_mention_marked_read_leaves_the_list_and_is_removed_on_discord() {
    let mut app = connected();
    app.dispatch(Action::OpenInbox);
    app.apply(Event::Mentions {
        result: Ok(vec![chat::SearchHit {
            room: "discord:10:11".into(),
            message: message("d:5", false),
        }]),
    });
    let effects = app.dispatch(Action::DeleteMention("d:5".into()));
    assert!(matches!(
        effects.as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::DeleteMention { item }))]
            if item == "d:5"
    ));
    assert!(app.state.inbox.as_ref().unwrap().mentions.is_empty());
}
