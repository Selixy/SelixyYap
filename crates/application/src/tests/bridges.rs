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
#[cfg(feature = "bridges")]
fn linking_shows_its_warning_then_asks_the_sidecar() {
    let mut app = Application::default();
    app.dispatch(Action::BridgeWarn(Network::Messenger));
    assert_eq!(app.state.bridge_warning, Some(Network::Messenger));
    let effects = app.dispatch(Action::BridgeLink(Network::Messenger));
    assert_eq!(app.state.bridge_warning, None);
    assert_eq!(app.state.bridges[&Network::Messenger], BridgeStatus::Starting);
    assert!(matches!(
        effects.first(),
        Some(crate::Effect::Backend(Command::Bridge(
            BridgeCommand::Link(Network::Messenger)
        )))
    ));
    app.apply(Event::Bridge(BridgeEvent::Status {
        network: Network::Messenger,
        status: BridgeStatus::Qr("code".into()),
    }));
    assert!(app.state.bridges[&Network::Messenger].linking());
}

#[test]
fn reloading_the_conversations_asks_once_and_ends_with_the_answer() {
    let mut app = Application::default();
    app.dispatch(Action::BridgeResync(Network::WhatsApp));
    assert!(app.state.bridge_resync.is_empty(), "not connected: nothing to reload");
    app.apply(Event::Bridge(BridgeEvent::Status {
        network: Network::WhatsApp,
        status: BridgeStatus::Connected,
    }));
    let effects = app.dispatch(Action::BridgeResync(Network::WhatsApp));
    assert!(matches!(
        effects.first(),
        Some(crate::Effect::Backend(Command::Bridge(
            BridgeCommand::Resync(Network::WhatsApp)
        )))
    ));
    assert!(app.state.bridge_resync.contains(&Network::WhatsApp));
    assert!(
        app.dispatch(Action::BridgeResync(Network::WhatsApp)).is_empty(),
        "a reload under way isn't asked again"
    );
    app.apply(Event::Bridge(BridgeEvent::Resynced(Network::WhatsApp)));
    assert!(app.state.bridge_resync.is_empty());
}
