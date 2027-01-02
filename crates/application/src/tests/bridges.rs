use selixyyap_model::network::stand_ins;
use super::*;
use selixyyap_model::bridges::{BridgeCommand, BridgeEvent, BridgeStatus};

fn room(id: &str, last: u64) -> ChatRoom {
    ChatRoom {
        thread_owner: None,
        network: Network::of(id),
        last_activity: Some(last),
        ..preview_room(id, id, true, 2)
    }
}

#[test]
fn bridged_rooms_join_the_list_and_can_be_pinned_across_networks() {
    let mut app = Application::default();
    app.apply(Event::Bridge(BridgeEvent::Rooms(vec![
        room("wa:acc:alice", 100),
        room("li:acc:bob", 200),
    ])));
    let ids: Vec<&str> = app.state.rooms.iter().map(|room| room.id.as_str()).collect();
    assert!(ids.contains(&"wa:acc:alice") && ids.contains(&"li:acc:bob"));
    app.dispatch(Action::Pin {
        room: "wa:acc:alice".into(),
        pinned: true,
    });
    assert_eq!(app.state.pinned, ["wa:acc:alice"]);
    app.apply(Event::Bridge(BridgeEvent::Rooms(vec![room("li:acc:bob", 200)])));
    assert_eq!(app.state.rooms.len(), 1);
}

#[test]
fn linking_shows_its_warning_then_asks_the_sidecar() {
    let mut app = Application::default();
    app.dispatch(Action::BridgeWarn(stand_ins::MS));
    assert_eq!(app.state.bridge_warning, Some(stand_ins::MS));
    let effects = app.dispatch(Action::BridgeLink(stand_ins::MS));
    assert_eq!(app.state.bridge_warning, None);
    assert_eq!(app.state.bridges[&stand_ins::MS], BridgeStatus::Starting);
    assert!(matches!(
        effects.first(),
        Some(crate::Effect::Backend(Command::Bridge(
            BridgeCommand::Link(stand_ins::MS)
        )))
    ));
    app.apply(Event::Bridge(BridgeEvent::Status {
        network: stand_ins::MS,
        status: BridgeStatus::Qr("code".into()),
    }));
    assert!(app.state.bridges[&stand_ins::MS].linking());
}

#[test]
fn reloading_the_conversations_asks_once_and_ends_with_the_answer() {
    let mut app = Application::default();
    app.dispatch(Action::BridgeResync(stand_ins::WA));
    assert!(app.state.bridge_resync.is_empty(), "not connected: nothing to reload");
    app.apply(Event::Bridge(BridgeEvent::Status {
        network: stand_ins::WA,
        status: BridgeStatus::Connected,
    }));
    let effects = app.dispatch(Action::BridgeResync(stand_ins::WA));
    assert!(matches!(
        effects.first(),
        Some(crate::Effect::Backend(Command::Bridge(
            BridgeCommand::Resync(stand_ins::WA)
        )))
    ));
    assert!(app.state.bridge_resync.contains(&stand_ins::WA));
    assert!(
        app.dispatch(Action::BridgeResync(stand_ins::WA)).is_empty(),
        "a reload under way isn't asked again"
    );
    app.apply(Event::Bridge(BridgeEvent::Resynced(stand_ins::WA)));
    assert!(app.state.bridge_resync.is_empty());
}
