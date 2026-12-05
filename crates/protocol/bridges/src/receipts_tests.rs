use std::os::unix::fs::PermissionsExt;

use serde_json::{Value, json};
use tokio::sync::mpsc::{self, UnboundedReceiver};

use super::{
    Bridges, Config, Wake,
    actor::Pending,
    translate,
    view::Media,
    wire::{Chat, Line},
};
use selixyyap_model::chat::{ChatMessage, Command, Delivery, Event, Receipt, SendOptions};
use selixyyap_model::network::Network;

const DM: &str = "wa:acc:alice";
const GROUP: &str = "wa:acc:team@g.us";

struct Harness {
    bridges: Bridges,
    seen: UnboundedReceiver<Event>,
    _dir: tempfile::TempDir,
}

fn harness(room: &str, members: u64) -> Harness {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("sidecar.sh");
    std::fs::write(&script, "#!/bin/sh\ncat > /dev/null\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (events, seen) = mpsc::unbounded_channel();
    let config = Config { root: dir.path().into(), sidecar: Some(script), key: Some([3; 32]) };
    let mut bridges = Bridges::with(config, events);
    let chat = Chat {
        id: room.into(),
        direct: members == 0,
        members,
        ..Chat::default()
    };
    bridges.rooms.insert(room.into(), translate::room(&chat));
    bridges.command(Command::Open(room.into()));
    Harness { bridges, seen, _dir: dir }
}

fn line(id: Option<u64>, result: Option<Value>, error: Option<&str>, event: Option<&str>, data: Option<Value>) -> Wake {
    Wake::Line(Line {
        id,
        result,
        error: error.map(str::to_owned),
        event: event.map(str::to_owned),
        data,
    })
}

impl Harness {
    fn pending_id(&self, wanted: fn(&Pending) -> bool) -> u64 {
        *self.bridges.pending.iter().find(|(_, pending)| wanted(pending)).map(|(id, _)| id).unwrap()
    }

    fn history(&mut self, messages: Value) {
        let id = self.pending_id(|pending| matches!(pending, Pending::History { .. }));
        self.bridges.handle(line(Some(id), Some(messages), None, None, None));
    }

    fn event(&mut self, name: &str, data: Value) {
        self.bridges.handle(line(None, None, None, Some(name), Some(data)));
    }

    fn receipt(&mut self, room: &str, message: &str, kind: &str, sender: &str) {
        self.event("receipt", json!({"chat": room, "message": message, "kind": kind, "sender": sender}));
    }

    fn shown(&mut self) -> Vec<ChatMessage> {
        let mut last = vec![];
        while let Ok(event) = self.seen.try_recv() {
            if let Event::Timeline { messages, .. } = event {
                last = messages.iter().map(|message| (**message).clone()).collect();
            }
        }
        last
    }
}

fn wire(room: &str, id: &str, mine: bool) -> Value {
    json!({"id": id, "chat": room, "sender": "x@s.whatsapp.net", "mine": mine, "text": "lorem", "time": 5})
}

fn levels(shown: &[ChatMessage]) -> Vec<Receipt> {
    shown.iter().map(|message| message.receipt).collect()
}

#[test]
fn own_messages_in_a_conversation_go_from_one_tick_to_read_and_the_others_show_none() {
    let mut chat = harness(DM, 0);
    chat.history(json!([wire(DM, "m2", false), wire(DM, "m1", true)]));
    assert_eq!(levels(&chat.shown()), [Receipt::Sent, Receipt::None]);
    chat.receipt(DM, "m1", "delivered", "alice@s.whatsapp.net");
    assert_eq!(levels(&chat.shown()), [Receipt::Delivered, Receipt::None]);
    chat.receipt(DM, "m1", "read", "alice@s.whatsapp.net");
    assert_eq!(levels(&chat.shown()), [Receipt::Read, Receipt::None]);
    chat.receipt(DM, "m2", "read", "alice@s.whatsapp.net");
    assert_eq!(levels(&chat.shown()), [Receipt::Read, Receipt::None], "never on theirs");
}

#[test]
fn a_group_message_turns_blue_only_once_all_the_others_read_it() {
    let mut chat = harness(GROUP, 4);
    chat.history(json!([wire(GROUP, "m1", true)]));
    chat.shown();
    for who in ["a", "b"] {
        chat.receipt(GROUP, "m1", "delivered", who);
    }
    assert_eq!(levels(&chat.shown()), [Receipt::Sent], "one of three is missing");
    chat.receipt(GROUP, "m1", "delivered", "c");
    assert_eq!(levels(&chat.shown()), [Receipt::Delivered]);
    chat.receipt(GROUP, "m1", "read", "a");
    chat.receipt(GROUP, "m1", "read", "b");
    chat.receipt(GROUP, "m1", "read", "a");
    assert_eq!(levels(&chat.shown()), [Receipt::Delivered], "two readers of three stay grey");
    chat.receipt(GROUP, "m1", "read", "c");
    assert_eq!(levels(&chat.shown()), [Receipt::Read]);
}

#[test]
fn receipts_that_came_before_the_conversation_opened_show_when_it_does() {
    let mut chat = harness(DM, 0);
    chat.receipt(DM, "m1", "read", "alice@s.whatsapp.net");
    chat.bridges.command(Command::Open(DM.into()));
    chat.history(json!([wire(DM, "m1", true)]));
    assert_eq!(levels(&chat.shown()), [Receipt::Read]);
}

#[test]
fn a_message_being_sent_shows_the_clock_until_the_answer_replaces_it() {
    let mut chat = harness(DM, 0);
    chat.history(json!([]));
    chat.shown();
    let send = Command::Send {
        room: DM.into(),
        body: "hello".into(),
        reply: None,
        options: SendOptions::default(),
        files: vec![],
    };
    chat.bridges.command(send);
    let shown = chat.shown();
    assert_eq!((shown.len(), shown[0].receipt, shown[0].delivery), (1, Receipt::Sending, Delivery::Sending));
    assert!(!shown[0].can_edit && !shown[0].can_delete);
    let id = chat.pending_id(|pending| matches!(pending, Pending::Send { .. }));
    chat.bridges.handle(line(Some(id), Some(wire(DM, "m9", true)), None, None, None));
    let shown = chat.shown();
    assert_eq!((shown.len(), shown[0].receipt, shown[0].delivery), (1, Receipt::Sent, Delivery::Sent));
    assert_eq!(shown[0].item, "b:m9");
}

#[test]
fn a_refused_send_takes_its_clock_away() {
    let mut chat = harness(DM, 0);
    chat.history(json!([]));
    let send = Command::Send {
        room: DM.into(),
        body: "hello".into(),
        reply: None,
        options: SendOptions::default(),
        files: vec![],
    };
    chat.bridges.command(send);
    assert_eq!(chat.shown().len(), 1);
    let id = chat.pending_id(|pending| matches!(pending, Pending::Send { .. }));
    chat.bridges.handle(line(Some(id), None, Some("offline"), None, None));
    assert!(chat.shown().is_empty());
}

#[test]
fn a_download_that_failed_before_the_messenger_connected_is_asked_again_once_it_does() {
    let mut chat = harness(DM, 0);
    let picture = json!({"id": "m1", "chat": DM, "sender": "a", "attachments": [{"id": "wam:x", "kind": "image", "size": 83000}]});
    chat.bridges.linked.insert(Network::WhatsApp);
    chat.bridges.open.as_mut().unwrap().view.trusted = true;
    chat.history(json!([picture]));
    chat.bridges.open.as_mut().unwrap().view.media.insert("wam:x".into(), Media::Failed);
    chat.bridges.open.as_mut().unwrap().refresh();
    let file = |chat: &mut Harness| chat.bridges.open.as_ref().unwrap().items()[0].attachments[0].clone();
    assert!(file(&mut chat).preview_failed);
    chat.event("account.status", json!({"network": "wa", "status": "connected"}));
    let file = file(&mut chat);
    assert!(!file.preview_failed);
    assert_eq!(file.fetch, selixyyap_model::chat::Fetch::Wanted);
}

#[test]
fn unavailable_history_is_forwarded_for_the_open_conversation_only() {
    let mut chat = harness(DM, 0);
    let told = |chat: &mut Harness| {
        std::iter::from_fn(|| chat.seen.try_recv().ok())
            .filter_map(|event| match event {
                Event::HistoryUnavailable { room } => Some(room),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    chat.event("history.unavailable", json!({"chat": GROUP}));
    assert!(told(&mut chat).is_empty(), "another conversation's gap is not the open one's");
    chat.event("history.unavailable", json!({"chat": DM}));
    assert_eq!(told(&mut chat), [DM]);
}
