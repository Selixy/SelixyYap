use std::collections::HashMap;

use super::{
    timeline::Timeline,
    view::{Person, View},
    wire::{Attachment, Message},
};
use selixyyap_model::chat::Fetch;
use selixyyap_model::network::Network;

const ROOM: &str = "wa:acc:alice";

fn picture() -> Attachment {
    Attachment {
        id: "wam:abc".into(),
        kind: "image".into(),
        size: 2048,
        ..Attachment::default()
    }
}

fn from_alice() -> Message {
    Message {
        id: "1".into(),
        chat: ROOM.into(),
        sender: "alice@s.whatsapp.net".into(),
        sender_name: "Alice".into(),
        time: 10,
        attachments: vec![picture()],
        ..Message::default()
    }
}

fn mine() -> Message {
    Message {
        id: "2".into(),
        sender: "me@s.whatsapp.net".into(),
        sender_name: "Old Full Name".into(),
        mine: true,
        text: "hi".into(),
        time: 11,
        ..from_alice()
    }
}

fn fetches(timeline: &Timeline) -> Vec<Fetch> {
    timeline.items().iter().map(|message| message.attachments[0].fetch).collect()
}

#[test]
fn a_picture_waits_for_its_button_until_this_account_writes_in_the_conversation() {
    let mut timeline = Timeline::new(ROOM.into());
    timeline.prepend(&[from_alice()]);
    assert_eq!(fetches(&timeline), [Fetch::Locked]);
    assert!(!timeline.view.trusted);
    timeline.upsert(&mine());
    assert!(timeline.view.trusted);
    assert_eq!(timeline.items()[0].attachments[0].fetch, Fetch::Wanted, "the first one follows");
}

#[test]
fn a_conversation_known_as_trusted_downloads_from_the_first_page() {
    let view = View { trusted: true, ..View::default() };
    let mut timeline = Timeline::with(ROOM.into(), view);
    timeline.prepend(&[from_alice()]);
    assert_eq!(fetches(&timeline), [Fetch::Wanted]);
}

#[test]
fn files_that_need_the_person_to_choose_never_download_by_themselves() {
    let mut message = from_alice();
    message.attachments = vec![
        Attachment { kind: "file".into(), ..picture() },
        Attachment { kind: "voice".into(), ..picture() },
        Attachment { size: 90 * 1024 * 1024, ..picture() },
    ];
    let view = View { trusted: true, ..View::default() };
    let mut timeline = Timeline::with(ROOM.into(), view);
    timeline.prepend(&[message]);
    let shown = timeline.items();
    assert!(shown[0].attachments.iter().all(|file| file.fetch == Fetch::Done));
}

#[test]
fn my_own_messages_carry_the_push_name_and_never_a_name_from_the_book() {
    let mut timeline = Timeline::new(ROOM.into());
    timeline.prepend(&[mine()]);
    assert_eq!(timeline.items()[0].author, "You", "the stored name is never shown");
    let me = Person { name: "Push Name".into(), avatar: "/avatars/me.jpg".into() };
    timeline.view.people = HashMap::from([("me@s.whatsapp.net".to_owned(), me)]);
    timeline.refresh();
    let message = &timeline.items()[0];
    assert_eq!(message.author, "Push Name");
    assert_eq!(message.avatar.as_deref(), Some("file:/avatars/me.jpg"));
}

#[test]
fn a_sender_shows_their_photo_and_a_one_to_one_conversation_falls_back_to_its_own() {
    let mut timeline = Timeline::new(ROOM.into());
    timeline.view.peer_avatar = Some("file:/avatars/alice-chat.jpg".into());
    timeline.prepend(&[from_alice()]);
    assert_eq!(
        timeline.items()[0].avatar.as_deref(),
        Some("file:/avatars/alice-chat.jpg")
    );
    let alice = Person { name: "Alice".into(), avatar: "/avatars/alice.jpg".into() };
    timeline.view.people.insert("alice@s.whatsapp.net".into(), alice);
    timeline.refresh();
    assert_eq!(timeline.items()[0].avatar.as_deref(), Some("file:/avatars/alice.jpg"));
    let mut group = Timeline::new("wa:acc:team@g.us".into());
    group.prepend(&[from_alice()]);
    assert_eq!(group.items()[0].avatar, None, "a group has no picture to lend");
}

#[test]
fn the_cache_path_is_a_hash_inside_the_private_media_folder() {
    let root = std::path::Path::new("/data");
    let one = super::media::cache_path(root, Network::WhatsApp, "wam:abc");
    assert_eq!(one, super::media::cache_path(root, Network::WhatsApp, "wam:abc"));
    assert_ne!(one, super::media::cache_path(root, Network::WhatsApp, "wam:abd"));
    assert_eq!(
        one.parent(),
        Some(std::path::Path::new("/data/plugins/selixy-whatsapp/media"))
    );
}
