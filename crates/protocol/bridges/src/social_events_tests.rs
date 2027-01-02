use selixyyap_model::network::stand_ins;
use serde_json::{Value, json};

use super::{
    BridgeCommand,
    actor::Pending,
    social_tests::{fake, line},
};
use selixyyap_model::chat::Command;
use selixyyap_model::social::{Capability, Direction, SocialEvent};

#[test]
fn a_connected_messenger_is_asked_for_its_lists_unless_it_cannot() {
    let mut fake = fake();
    let status = |capabilities: Value| {
        line(
            json!({"event": "account.status", "data": {"network": "wa", "status": "connected", "capabilities": capabilities}}),
        )
    };
    fake.bridges.linked.insert(stand_ins::WA);
    fake.bridges.take_in(status(json!(["block"])));
    assert!(
        fake.bridges
            .pending
            .values()
            .any(|pending| matches!(pending, Pending::Blocklist { .. }))
    );
    assert!(
        !fake
            .bridges
            .pending
            .values()
            .any(|pending| matches!(pending, Pending::RequestList { .. }))
    );
    assert_eq!(
        fake.social(),
        [SocialEvent::Capabilities {
            network: stand_ins::WA,
            list: vec![Capability::Block]
        }]
    );
    let mut all = self::fake();
    all.bridges.linked.insert(stand_ins::WA);
    all.bridges.take_in(line(
        json!({"event": "account.status", "data": {"network": "wa", "status": "connected"}}),
    ));
    assert!(
        all.bridges
            .pending
            .values()
            .any(|pending| matches!(pending, Pending::Blocklist { .. }))
    );
    assert!(
        all.bridges
            .pending
            .values()
            .any(|pending| matches!(pending, Pending::RequestList { .. }))
    );
    assert!(
        all.social().is_empty(),
        "no capabilities said, none announced"
    );
}

#[test]
fn the_lists_and_the_events_reach_the_application_as_social_events() {
    let mut fake = fake();
    fake.bridges.linked.insert(stand_ins::IG);
    fake.bridges.take_in(line(
        json!({"event": "account.status", "data": {"network": "ig", "status": "connected"}}),
    ));
    let blocked = fake.pending(|pending| matches!(pending, Pending::Blocklist { .. }));
    let requests = fake.pending(|pending| matches!(pending, Pending::RequestList { .. }));
    fake.bridges.take_in(line(
        json!({"id": blocked, "result": [{"id": "u1", "name": "Lorem", "avatar": "/tmp/a.jpg"}]}),
    ));
    fake.bridges.take_in(line(json!({"id": requests, "result": [
        {"id": "r1", "name": "Ipsum", "avatar": "", "direction": "in"},
        {"id": "r2", "name": "Dolor", "avatar": "", "direction": "out"}
    ]})));
    fake.bridges.take_in(line(json!({"event": "blocklist.upsert", "data": {"network": "ig", "id": "u2", "name": "Sit", "avatar": ""}})));
    fake.bridges.take_in(line(
        json!({"event": "blocklist.remove", "data": {"network": "ig", "id": "u1"}}),
    ));
    fake.bridges.take_in(line(json!({"event": "request.upsert", "data": {"network": "ig", "id": "r3", "name": "Amet", "avatar": "", "direction": "in"}})));
    fake.bridges.take_in(line(
        json!({"event": "request.remove", "data": {"network": "ig", "id": "r1"}}),
    ));
    let mut social = selixyyap_model::social::Social::default();
    for event in fake.social() {
        social.apply(event);
    }
    let blocked: Vec<_> = social
        .blocked()
        .map(|(_, entry)| entry.id.as_str())
        .collect();
    assert_eq!(blocked, ["u2"]);
    let requests: Vec<_> = social
        .requests()
        .map(|(_, found)| (found.entry.id.as_str(), found.direction))
        .collect();
    assert_eq!(
        requests,
        [("r2", Direction::Outgoing), ("r3", Direction::Incoming)]
    );
}

#[test]
fn an_unsupported_answer_disables_the_action_without_failing() {
    let mut fake = fake();
    fake.bridges.command(Command::Bridge(BridgeCommand::Block {
        network: stand_ins::LI,
        user: "x".into(),
    }));
    let id = fake.pending(|pending| matches!(pending, Pending::Social { .. }));
    fake.bridges
        .take_in(line(json!({"id": id, "error": "unsupported"})));
    let mut social = selixyyap_model::social::Social::default();
    for event in fake.social() {
        social.apply(event);
    }
    assert!(!social.supports(stand_ins::LI, Capability::Block));
    assert!(social.supports(stand_ins::LI, Capability::Requests));
}

#[test]
fn a_messenger_switched_off_takes_its_conversations_away() {
    let mut fake = fake();
    fake.bridges
        .programs
        .insert("plugin-wa".into(), "/bin/true".into());
    fake.bridges.take_in(line(
        json!({"event": "chat.upsert", "data": {"id": "wa:acc:alice", "account": "acc", "name": "Alice", "direct": true}}),
    ));
    assert_eq!(fake.bridges.rooms.len(), 1);
    fake.bridges.plugins(Default::default());
    assert!(fake.bridges.rooms.is_empty());
}
