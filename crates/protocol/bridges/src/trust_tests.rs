use tokio::sync::mpsc::{self, UnboundedReceiver};

use super::{
    BridgeEvent, Bridges, Config,
    timeline::Timeline,
    translate,
    wire::{Attachment, Chat, Message},
};
use selixyyap_model::chat::{Event, Fetch};

const ROOM: &str = "wa:acc:alice";

fn bridges(root: &std::path::Path) -> (Bridges, UnboundedReceiver<Event>) {
    let (events, inbox) = mpsc::unbounded_channel();
    let config = Config { root: root.to_path_buf(), ..Config::default() };
    (Bridges::with(config, events), inbox)
}

fn from_alice() -> Message {
    Message {
        id: "1".into(),
        chat: ROOM.into(),
        sender: "alice@s.whatsapp.net".into(),
        time: 10,
        attachments: vec![Attachment {
            id: "wam:abc".into(),
            kind: "image".into(),
            size: 2048,
            ..Attachment::default()
        }],
        ..Message::default()
    }
}

fn fetch_in(bridges: &Bridges, wire: Message) -> Fetch {
    let mut timeline = Timeline::with(ROOM.into(), bridges.view_of(ROOM));
    timeline.prepend(&[wire]);
    timeline.items()[0].attachments[0].fetch
}

#[test]
fn a_conversation_the_sidecar_trusts_downloads_by_itself() {
    let dir = tempfile::tempdir().unwrap();
    let (mut bridges, _inbox) = bridges(dir.path());
    assert_eq!(fetch_in(&bridges, from_alice()), Fetch::Locked);
    bridges.sidecar_trusts(ROOM, true);
    assert_eq!(fetch_in(&bridges, from_alice()), Fetch::Wanted);
    bridges.sidecar_trusts(ROOM, false);
    assert_eq!(fetch_in(&bridges, from_alice()), Fetch::Locked);
}

#[test]
fn the_wire_chat_carries_the_sidecar_s_trust() {
    let chat: Chat = serde_json::from_str(r#"{"id":"wa:acc:alice","trusted":true}"#).unwrap();
    assert!(chat.trusted);
    let chat: Chat = serde_json::from_str(r#"{"id":"wa:acc:alice"}"#).unwrap();
    assert!(!chat.trusted);
}

#[test]
fn the_persons_choice_wins_over_every_rule_and_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let (mut bridges, _inbox) = bridges(dir.path());
    bridges.choose_trust(ROOM.into(), true);
    assert_eq!(fetch_in(&bridges, from_alice()), Fetch::Wanted);
    bridges.sidecar_trusts(ROOM, true);
    bridges.choose_trust(ROOM.into(), false);
    assert_eq!(fetch_in(&bridges, from_alice()), Fetch::Locked, "a trusted one can be refused");
    let (again, _inbox) = self::bridges(dir.path());
    assert_eq!(fetch_in(&again, from_alice()), Fetch::Locked, "the choice outlives the session");
}

#[test]
fn writing_in_a_conversation_trusts_it_unless_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (mut bridges, _inbox) = bridges(dir.path());
    let mine = Message { mine: true, ..from_alice() };
    let mut timeline = Timeline::with(ROOM.into(), bridges.view_of(ROOM));
    timeline.upsert(&mine);
    assert!(timeline.view.trusts());
    bridges.choose_trust(ROOM.into(), false);
    let mut refused = Timeline::with(ROOM.into(), bridges.view_of(ROOM));
    refused.upsert(&mine);
    assert!(!refused.view.trusts());
}

#[test]
fn with_the_protection_off_every_file_downloads_by_itself() {
    let dir = tempfile::tempdir().unwrap();
    let (mut bridges, _inbox) = bridges(dir.path());
    bridges.protect_media(false);
    assert_eq!(fetch_in(&bridges, from_alice()), Fetch::Wanted);
    bridges.choose_trust(ROOM.into(), false);
    assert_eq!(fetch_in(&bridges, from_alice()), Fetch::Wanted, "nothing is held back");
    bridges.protect_media(true);
    assert_eq!(fetch_in(&bridges, from_alice()), Fetch::Locked);
}

#[test]
fn the_window_is_told_which_conversations_are_trusted() {
    let dir = tempfile::tempdir().unwrap();
    let (mut bridges, mut inbox) = bridges(dir.path());
    let chat: Chat = serde_json::from_str(r#"{"id":"wa:acc:alice","trusted":true}"#).unwrap();
    bridges.rooms.insert(chat.id.clone(), translate::room(&chat));
    bridges.announce_trust();
    let told = std::iter::from_fn(|| inbox.try_recv().ok())
        .find_map(|event| match event {
            Event::Bridge(BridgeEvent::MediaTrust(rooms)) => Some(rooms),
            _ => None,
        });
    assert!(told.is_none(), "not trusted yet");
    bridges.sidecar_trusts(ROOM, true);
    bridges.announce_trust();
    let told = std::iter::from_fn(|| inbox.try_recv().ok())
        .find_map(|event| match event {
            Event::Bridge(BridgeEvent::MediaTrust(rooms)) => Some(rooms),
            _ => None,
        })
        .unwrap();
    assert!(told.contains(ROOM));
}
