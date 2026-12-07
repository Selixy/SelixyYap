use super::*;
use selixyyap_model::bridges::BridgeCommand;
use selixyyap_model::chat::{Attachment, Fetch};

const ROOM: &str = "wa:acc:alice";

fn picture(fetch: Fetch) -> Attachment {
    Attachment {
        id: None,
        name: "Picture".into(),
        size: Some(1000),
        image: true,
        dimensions: None,
        preview: None,
        preview_failed: false,
        text: Default::default(),
        fetch,
        placement: chat::Placement::Message,
        gif: None,
        spoiler: false,
        video: false,
        url: None,
        description: None,
    }
}

fn open_room(fetch: Fetch) -> Application {
    let mut app = connected();
    app.apply(Event::Rooms(RoomIndex {
        rooms: vec![preview_room(ROOM, "Alice", true, 2)],
        servers: vec![],
    }));
    app.dispatch(Action::Open(ROOM.into()));
    app.apply(Event::Timeline {
        room: ROOM.into(),
        messages: timeline(vec![ChatMessage {
            attachments: vec![picture(fetch)],
            ..message("b:1", false)
        }]),
    });
    app
}

fn on_screen() -> Action {
    Action::VisibleMessages {
        room: ROOM.into(),
        items: vec!["b:1".into()],
        at_end: true,
    }
}

fn downloads(effects: Vec<Effect>) -> Vec<(String, usize)> {
    effects
        .into_iter()
        .flat_map(|effect| match effect {
            Effect::Backend(Command::Bridge(BridgeCommand::Media { room, items })) => {
                assert_eq!(room, ROOM);
                items
            }
            _ => vec![],
        })
        .collect()
}

#[test]
fn a_file_on_screen_in_a_trusted_conversation_downloads_by_itself() {
    let mut app = open_room(Fetch::Wanted);
    assert_eq!(downloads(app.dispatch(on_screen())), vec![("b:1".to_owned(), 0)]);
}

#[test]
fn a_file_in_a_conversation_never_written_in_waits_for_its_button() {
    let mut app = open_room(Fetch::Locked);
    assert!(downloads(app.dispatch(on_screen())).is_empty());
    let asked = app.dispatch(Action::BridgeFetch {
        item: "b:1".into(),
        index: 0,
    });
    assert_eq!(downloads(asked), vec![("b:1".to_owned(), 0)]);
}

#[test]
fn a_file_off_screen_or_done_is_not_downloaded() {
    let mut app = open_room(Fetch::Done);
    assert!(downloads(app.dispatch(on_screen())).is_empty());
    let mut app = open_room(Fetch::Wanted);
    assert!(downloads(app.apply(Event::Sync(true))).is_empty(), "nothing is on screen yet");
}

fn backend(effects: Vec<Effect>) -> Vec<BridgeCommand> {
    effects
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::Backend(Command::Bridge(command)) => Some(command),
            _ => None,
        })
        .collect()
}

#[test]
fn the_conversation_menu_offers_the_opposite_of_what_stands() {
    let mut app = open_room(Fetch::Locked);
    let choices = app.state.menu_choices(ROOM);
    assert!(choices.contains(&MenuChoice::TrustMedia));
    assert!(!choices.contains(&MenuChoice::DistrustMedia));
    app.apply(Event::Bridge(selixyyap_model::bridges::BridgeEvent::MediaTrust(
        [ROOM.to_owned()].into(),
    )));
    let choices = app.state.menu_choices(ROOM);
    assert!(choices.contains(&MenuChoice::DistrustMedia));
    assert!(!choices.contains(&MenuChoice::TrustMedia));
}

#[test]
fn choosing_for_a_conversation_and_the_protection_reach_the_messengers() {
    let mut app = open_room(Fetch::Locked);
    let asked = backend(app.dispatch(Action::TrustMedia { room: ROOM.into(), trusted: true }));
    assert_eq!(asked, [BridgeCommand::Trust { room: ROOM.into(), trusted: true }]);
    let asked = backend(app.dispatch(Action::ProtectMedia(false)));
    assert_eq!(asked, [BridgeCommand::Protect(false)]);
    let other = backend(app.dispatch(Action::TrustMedia { room: "!room:matrix".into(), trusted: true }));
    assert!(other.is_empty(), "only messengers' conversations");
}
