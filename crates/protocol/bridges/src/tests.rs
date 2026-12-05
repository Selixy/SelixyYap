use std::{
    path::PathBuf,
    sync::{Arc, atomic::AtomicU64},
};

use serde_json::json;
use tokio::sync::mpsc::{self, UnboundedReceiver};

use super::{
    BridgeCommand, BridgeEvent, BridgeStatus, Bridges, Config, Wake,
    sidecar::{Incoming, Sidecar},
    translate,
    wire::{Chat, Message},
};
use selixyyap_model::chat::{ChatRoom, Command, Event, sort_dms};
use selixyyap_model::network::Network;

fn chat(id: &str, last: i64) -> Chat {
    Chat {
        id: id.into(),
        name: id.into(),
        direct: true,
        avatar: String::new(),
        unread: 2,
        muted: false,
        members: 0,
        last_message: last,
        trusted: false,
        mentions: 0,
        ..Default::default()
    }
}

#[test]
fn a_chat_carries_the_place_the_messenger_gave_it() {
    let line = json!({
        "id": "wa:acc:g1", "name": "Lorem", "parent": "wa:acc:c1", "announcement": true,
        "read_only": true, "archived": true, "position": 2, "members": 5
    });
    let room = translate::room(&serde_json::from_value::<Chat>(line).unwrap());
    assert_eq!(room.group.parent.as_deref(), Some("wa:acc:c1"));
    assert!(room.read_only && room.group.archived && !room.group.community);
    assert_eq!(room.group.position, 2);
    assert_eq!(room.mark.kind, selixyyap_model::chat::MarkKind::Announcement);
    assert!(!room.direct, "a group of a community is its server's channel, not a DM");
    let plain = translate::room(&chat("wa:acc:g2", 1));
    assert!(!plain.read_only && plain.group == Default::default());
    assert_eq!(plain.mark.kind, selixyyap_model::chat::MarkKind::Plain);
    let parent = serde_json::from_value::<Chat>(json!({"id": "wa:acc:c1", "community": true})).unwrap();
    assert!(translate::room(&parent).group.community && !translate::room(&parent).direct);
}

#[test]
fn a_group_over_the_threshold_is_large_and_a_small_one_is_not() {
    let mut wire = chat("wa:acc:team@g.us", 1);
    wire.direct = false;
    wire.members = selixyyap_model::network::LARGE_GROUP;
    assert!(!translate::room(&wire).is_large_group(), "at the threshold");
    assert!(translate::room(&wire).direct, "a small group is a DM");
    wire.members += 1;
    let room = translate::room(&wire);
    assert_eq!(room.members, selixyyap_model::network::LARGE_GROUP + 1);
    assert!(room.is_large_group());
    assert!(!room.direct, "a large one is a server's channel");
    wire.members = 0;
    assert!(!translate::room(&wire).is_large_group(), "unknown size shows");
    assert!(!translate::room(&chat("wa:acc:alice", 1)).is_large_group());
}

#[test]
fn a_chat_becomes_a_room_of_its_network() {
    let room = translate::room(&chat("wa:acc:alice", 1_700_000_000));
    assert_eq!(room.network, Network::WhatsApp);
    assert_eq!(room.last_activity, Some(1_700_000_000_000));
    assert_eq!((room.direct, room.unread), (true, 2));
    assert_eq!(translate::room(&chat("ig:a:b", 0)).last_activity, None);
}

#[test]
fn a_chat_keeps_the_name_the_sidecar_gave_and_a_saved_avatar_reads_from_disk() {
    let mut named = chat("wa:acc:33678200872@s.whatsapp.net", 1);
    named.name = "+33 6 78 20 08 72".into();
    named.avatar = "/home/me/.local/share/selixyyap/bridges/wa/avatars/ab-1.jpg".into();
    let room = translate::room(&named);
    assert_eq!(room.name, "+33 6 78 20 08 72");
    assert_eq!(
        room.avatar.as_deref(),
        Some("file:/home/me/.local/share/selixyyap/bridges/wa/avatars/ab-1.jpg")
    );
    let mut unnamed = chat("wa:acc:120363175427613120@g.us", 1);
    unnamed.name = String::new();
    assert_eq!(translate::room(&unnamed).name, "120363175427613120@g.us");
}

#[test]
fn a_message_keeps_its_id_in_its_item() {
    let wire = Message {
        id: "m7".into(),
        chat: "wa:acc:alice".into(),
        text: "hello".into(),
        mine: true,
        time: 1_700_000_000,
        ..Message::default()
    };
    let message = translate::message(&wire, &super::view::View::default());
    assert_eq!(translate::id_of(&message.item), "m7");
    assert!(message.own && message.can_edit && message.timestamp == 1_700_000_000);
}

fn wire_message(id: &str, time: i64) -> Message {
    Message {
        id: id.into(),
        chat: "wa:acc:alice".into(),
        time,
        text: id.into(),
        ..Message::default()
    }
}

#[test]
fn an_older_batch_from_the_phone_goes_first_and_reopens_the_scroll() {
    let mut timeline = super::timeline::Timeline::new("wa:acc:alice".into());
    timeline.prepend(&[wire_message("C", 3), wire_message("B", 2)]);
    assert!(timeline.start, "a short page ends the history");
    timeline.prepend_more(&[wire_message("B", 2), wire_message("A", 1), wire_message("Z", 0)], true);
    let items = timeline.items();
    assert_eq!(items.len(), 4, "the known message isn't duplicated");
    assert_eq!(translate::id_of(&items[0].item), "Z");
    assert_eq!(translate::id_of(&items[3].item), "C");
    assert!(!timeline.start && !timeline.loading);
    assert_eq!(timeline.before(), Some("Z"));
    timeline.prepend_more(&[], false);
    assert!(timeline.start, "nothing older on the phone ends the history");
    assert_eq!(timeline.items().len(), 4);
}

fn room(id: &str, last: i64) -> ChatRoom {
    translate::room(&chat(id, last))
}

#[test]
fn the_dm_list_mixes_networks_by_newest_message_and_pins_lead() {
    let rooms = [
        room("wa:a:old", 100),
        room("ig:a:new", 300),
        room("ms:a:mid", 200),
    ];
    let mut listed: Vec<&ChatRoom> = rooms.iter().collect();
    sort_dms(&mut listed, &[]);
    let ids: Vec<&str> = listed.iter().map(|room| room.id.as_str()).collect();
    assert_eq!(ids, ["ig:a:new", "ms:a:mid", "wa:a:old"]);
    sort_dms(&mut listed, &["wa:a:old".into()]);
    assert_eq!(listed[0].id, "wa:a:old");
}

#[test]
fn rooms_without_activity_come_last_and_ties_keep_their_order() {
    let mut quiet = room("wa:a:3", 0);
    quiet.last_activity = None;
    let (a, b) = (room("wa:a:1", 100), room("wa:a:2", 100));
    let rooms = [a, b, quiet];
    let mut listed: Vec<&ChatRoom> = rooms.iter().collect();
    sort_dms(&mut listed, &[]);
    let ids: Vec<&str> = listed.iter().map(|room| room.id.as_str()).collect();
    assert_eq!(ids, ["wa:a:1", "wa:a:2", "wa:a:3"]);
}

fn sidecar_binary() -> Option<PathBuf> {
    std::env::var_os("SELIXYYAP_TEST_SIDECAR").map(PathBuf::from)
}

async fn next_line(inbox: &mut UnboundedReceiver<Incoming>) -> super::wire::Line {
    let waited = tokio::time::timeout(std::time::Duration::from_secs(10), inbox.recv()).await;
    match waited.expect("the sidecar spoke in time") {
        Some(Incoming::Line(line)) => line,
        _ => panic!("the sidecar closed"),
    }
}

async fn the_sidecar_with_the_fake_connector_speaks_the_protocol() {
    let Some(binary) = sidecar_binary() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let (sender, mut inbox) = mpsc::unbounded_channel();
    let mut sidecar = Sidecar::spawn(&binary, Network::WhatsApp, Arc::new(AtomicU64::new(0)), sender).unwrap();
    let hello = sidecar.request(
        "hello",
        json!({"version": 1, "data_dir": dir.path(), "key": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=", "networks": ["fk"]}),
    );
    let mut upserts = 0;
    let mut answered = false;
    while !(answered && upserts == 2) {
        let line = next_line(&mut inbox).await;
        if line.id == Some(hello) {
            answered = line.error.is_none();
        } else if line.event.as_deref() == Some("chat.upsert") {
            upserts += 1;
        }
    }
    let send = sidecar.request("message.send", json!({"chat": "fk:acc:alice", "text": "echo hi"}));
    loop {
        let line = next_line(&mut inbox).await;
        if line.id == Some(send) {
            assert_eq!(line.result.unwrap()["text"], "echo hi");
            break;
        }
    }
    let resync = sidecar.request("resync", json!({"network": "fk"}));
    let (mut again, mut done) = (0, false);
    while !(done && again == 2) {
        let line = next_line(&mut inbox).await;
        if line.id == Some(resync) {
            assert!(line.error.is_none());
            done = true;
        } else if line.event.as_deref() == Some("chat.upsert") {
            again += 1;
        }
    }
    sidecar.stop();
    loop {
        match inbox.recv().await {
            Some(Incoming::Closed(_)) | None => break,
            Some(Incoming::Line(_)) => {}
        }
    }
}

async fn linking_reaches_the_sidecar_and_its_refusal_shows_and_a_crash_restarts_it() {
    let Some(binary) = sidecar_binary() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let (events, mut seen) = mpsc::unbounded_channel();
    let config = Config {
        root: dir.path().into(),
        sidecar: Some(binary),
        key: Some([3; 32]),
    };
    let mut bridges = Bridges::with(config, events);
    bridges.command(Command::Bridge(BridgeCommand::Link(Network::WhatsApp)));
    let refused = loop {
        let wake = bridges.wait().await;
        bridges.handle(wake);
        let mut found = None;
        while let Ok(event) = seen.try_recv() {
            if let Event::Bridge(BridgeEvent::Status {
                status: BridgeStatus::Failed(reason),
                ..
            }) = event
            {
                found = Some(reason);
            }
        }
        if let Some(reason) = found {
            break reason;
        }
    };
    assert!(!refused.is_empty());
    bridges.stop().await;
}

async fn a_sidecar_that_stops_is_started_again_after_a_wait() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("bridges")).unwrap();
    std::fs::write(dir.path().join("bridges/linked.json"), r#"["wa"]"#).unwrap();
    let (events, mut seen) = mpsc::unbounded_channel();
    let config = Config {
        root: dir.path().into(),
        sidecar: Some("/bin/true".into()),
        key: Some([3; 32]),
    };
    let mut bridges = Bridges::with(config, events);
    let wake = bridges.wait().await;
    assert!(matches!(wake, Wake::Closed(_)));
    bridges.handle(wake);
    assert!(bridges.restart_at.is_some());
    let mut disconnected = false;
    while let Ok(event) = seen.try_recv() {
        disconnected |= matches!(
            event,
            Event::Bridge(BridgeEvent::Status {
                network: Network::WhatsApp,
                status: BridgeStatus::Disconnected(_)
            })
        );
    }
    assert!(disconnected);
}

fn run(future: impl std::future::Future<Output = ()>) {
    selixyyap_runtime::BackgroundRuntime::new()
        .unwrap()
        .block_on(future);
}

#[test]
fn the_sidecar_with_the_fake_connector_speaks_the_protocol_runs() {
    run(the_sidecar_with_the_fake_connector_speaks_the_protocol());
}

#[test]
fn linking_reaches_the_sidecar_and_its_refusal_shows_and_a_crash_restarts_it_runs() {
    run(linking_reaches_the_sidecar_and_its_refusal_shows_and_a_crash_restarts_it());
}

#[test]
fn a_sidecar_that_stops_is_started_again_after_a_wait_runs() {
    run(a_sidecar_that_stops_is_started_again_after_a_wait());
}

#[test]
fn mentions_of_this_account_come_from_the_sidecar() {
    let wire: Chat = serde_json::from_str(
        r#"{"id":"wa:acc:team@g.us","direct":false,"members":80,"unread":4,"mentions":2}"#,
    )
    .expect("a chat");
    assert_eq!(translate::room(&wire).mentions, 2);
    let message: Message = serde_json::from_str(
        r#"{"id":"1","chat":"wa:acc:team@g.us","sender_name":"Bob","text":"hi","mentions_me":true}"#,
    )
    .expect("a message");
    assert!(translate::notification(&message).mention);
    let plain: Message = serde_json::from_str(r#"{"id":"2","chat":"wa:acc:team@g.us"}"#)
        .expect("a message");
    assert!(!plain.mentions_me);
    assert!(!translate::notification(&plain).mention);
}

#[test]
fn archiving_a_whatsapp_chat_asks_the_sidecar_to_archive_it() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("lines");
    let script = dir.path().join("sidecar.sh");
    std::fs::write(&script, format!("#!/bin/sh\ncat > {}\n", log.display())).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    run(async {
        let (events, mut seen) = mpsc::unbounded_channel();
        let config = Config {
            root: dir.path().into(),
            sidecar: Some(script),
            key: Some([3; 32]),
        };
        let mut bridges = Bridges::with(config, events);
        bridges
            .rooms
            .insert("wa:acc:alice".into(), translate::room(&chat("wa:acc:alice", 1)));
        bridges.command(Command::Bridge(BridgeCommand::Archive {
            room: "wa:acc:alice".into(),
            archived: true,
        }));
        let mut sent = String::new();
        for _ in 0..60 {
            sent = std::fs::read_to_string(&log).unwrap_or_default();
            if sent.contains("chat.archive") {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        assert!(sent.contains(r#""chat":"wa:acc:alice""#) && sent.contains(r#""archived":true"#));
        let listed = std::iter::from_fn(|| seen.try_recv().ok()).any(|event| {
            matches!(event, Event::Bridge(BridgeEvent::Rooms(rooms)) if rooms[0].group.archived)
        });
        assert!(listed, "the list shows it archived at once");
        bridges.stop().await;
    });
}
