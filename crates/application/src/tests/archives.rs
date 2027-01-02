use selixyyap_model::network::stand_ins;
use super::*;
use selixyyap_model::bridges::BridgeCommand;
use selixyyap_model::bridges::BridgeEvent;
use selixyyap_model::chat::GroupPlace;

fn dm(archived: bool) -> ChatRoom {
    ChatRoom {
        thread_owner: None,
        network: stand_ins::WA,
        group: GroupPlace {
            archived,
            ..Default::default()
        },
        ..preview_room("wa:acc:alice", "Alice", true, 2)
    }
}

fn listed(app: &Application) -> Vec<String> {
    app.state
        .scoped_rooms()
        .map(|room| room.id.clone())
        .collect()
}

#[test]
fn archiving_a_whatsapp_dm_tells_whatsapp_and_leaves_the_list_and_back() {
    let mut app = Application::default();
    app.apply(Event::Bridge(BridgeEvent::Rooms(vec![dm(false)])));
    app.dispatch(Action::SelectRoom("wa:acc:alice".into()));
    let effects = app.dispatch(Action::Archive {
        id: "wa:acc:alice".into(),
        archived: true,
    });
    assert!(effects.iter().any(|effect| matches!(
        effect,
        Effect::Backend(Command::Bridge(BridgeCommand::Archive { room, archived: true }))
            if room == "wa:acc:alice"
    )));
    assert!(listed(&app).is_empty());
    assert_eq!(app.state.archived_items().len(), 1);
    let effects = app.dispatch(Action::Archive {
        id: "wa:acc:alice".into(),
        archived: false,
    });
    assert!(effects.iter().any(|effect| matches!(
        effect,
        Effect::Backend(Command::Bridge(BridgeCommand::Archive { archived: false, .. }))
    )));
    assert_eq!(listed(&app), ["wa:acc:alice"]);
    assert!(app.state.archived_items().is_empty());
}

#[test]
fn a_chat_the_phone_archived_moves_to_the_archives_and_stays_there() {
    let mut app = Application::default();
    app.apply(Event::Bridge(BridgeEvent::Rooms(vec![dm(true)])));
    assert!(listed(&app).is_empty());
    let mut busy = dm(true);
    busy.unread = 5;
    app.apply(Event::Bridge(BridgeEvent::Rooms(vec![busy])));
    assert!(listed(&app).is_empty(), "a message doesn't bring it back");
    assert_eq!(app.state.archived_items()[0].kind, ArchivedKind::Dm);
}

#[test]
fn a_discord_server_archives_on_this_device_and_nothing_goes_to_discord() {
    let mut app = Application::default();
    app.state.servers.push(Arc::new(ChatServer {
        id: "discord:1".into(),
        name: "Lorem".into(),
        discord: true,
        ..ChatServer::default()
    }));
    let effects = app.dispatch(Action::Archive {
        id: "discord:1".into(),
        archived: true,
    });
    assert!(effects.is_empty(), "no request, to Discord or anyone");
    assert!(app.state.server_hidden("discord:1"));
    assert_eq!(app.state.archived_items()[0].kind, ArchivedKind::Server);
    assert!(app.dispatch(Action::Archive {
        id: "discord:1".into(),
        archived: false,
    })
    .is_empty());
    assert!(!app.state.server_hidden("discord:1"));
    assert!(app.state.archived.is_empty());
}
