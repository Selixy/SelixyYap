use selixyyap_model::network::stand_ins;
use super::*;
use selixyyap_model::bridges::BridgeEvent;
use selixyyap_model::chat::GroupPlace;
use selixyyap_model::network::LARGE_GROUP;

fn community(id: &str, name: &str) -> ChatRoom {
    ChatRoom {
        thread_owner: None,
        network: Network::of(id),
        group: GroupPlace {
            community: true,
            ..Default::default()
        },
        ..preview_room(id, name, false, 9)
    }
}

fn member(id: &str, name: &str, parent: &str, position: u32, members: u64) -> ChatRoom {
    ChatRoom {
        thread_owner: None,
        network: Network::of(id),
        group: GroupPlace {
            parent: Some(parent.to_owned()),
            position,
            ..Default::default()
        },
        ..preview_room(id, name, true, members)
    }
}

fn app(rooms: Vec<ChatRoom>) -> Application {
    let mut app = Application::default();
    app.apply(Event::Bridge(BridgeEvent::Rooms(rooms)));
    app
}

fn server<'a>(app: &'a Application, id: &str) -> Option<&'a ChatServer> {
    app.state
        .servers
        .iter()
        .map(Arc::as_ref)
        .find(|server| server.id == id)
}

#[test]
fn a_community_is_one_server_with_its_groups_as_channels_in_the_messengers_order() {
    let app = app(vec![
        community("wa:acc:c1", "Orbit"),
        member("wa:acc:g3", "Third", "wa:acc:c1", 3, LARGE_GROUP + 20),
        member("wa:acc:g1", "First", "wa:acc:c1", 1, 4),
        member("wa:acc:g2", "Second", "wa:acc:c1", 2, 12),
        community("wa:acc:c2", "Harbor"),
        member("wa:acc:h1", "Only", "wa:acc:c2", 0, 3),
        member("wa:acc:h2", "Later", "wa:acc:c2", 2, 3),
        member("wa:acc:h3", "Earlier", "wa:acc:c2", 1, 3),
    ]);
    let orbit = server(&app, "wa:acc:c1").expect("Orbit's server");
    assert_eq!(orbit.name, "Orbit");
    assert_eq!(orbit.channels, ["wa:acc:g1", "wa:acc:g2", "wa:acc:g3"]);
    let harbor = server(&app, "wa:acc:c2").expect("Harbor's server");
    assert_eq!(
        harbor.channels,
        ["wa:acc:h3", "wa:acc:h2", "wa:acc:h1"],
        "no rank last"
    );
    assert_eq!(
        app.state.servers.len(),
        2,
        "one server per community, none per group"
    );
}

#[test]
fn the_community_is_no_channel_and_its_groups_are_no_dms() {
    let app = app(vec![
        community("wa:acc:c1", "Orbit"),
        member("wa:acc:g1", "First", "wa:acc:c1", 1, 4),
        small_alone(),
    ]);
    let channels: Vec<&String> = app
        .state
        .servers
        .iter()
        .flat_map(|server| &server.channels)
        .collect();
    assert!(
        !channels.iter().any(|id| *id == "wa:acc:c1"),
        "the parent is no room of its server"
    );
    let dms: Vec<&str> = app
        .state
        .rooms
        .iter()
        .filter(|room| room.direct)
        .map(|room| room.id.as_str())
        .collect();
    assert_eq!(
        dms,
        ["wa:acc:alone"],
        "only the group outside any community is a DM"
    );
}

fn small_alone() -> ChatRoom {
    ChatRoom {
        thread_owner: None,
        network: stand_ins::WA,
        ..preview_room("wa:acc:alone", "Alone", true, 5)
    }
}

#[test]
fn a_group_whose_community_is_unknown_stands_alone() {
    let app = app(vec![
        member("wa:acc:g1", "Small", "wa:acc:gone", 1, 4),
        member("wa:acc:g2", "Large", "wa:acc:gone", 2, LARGE_GROUP + 1),
    ]);
    assert!(server(&app, "wa:acc:g1").is_none());
    assert!(
        app.state
            .rooms
            .iter()
            .any(|room| room.id == "wa:acc:g1" && room.direct)
    );
    assert_eq!(
        server(&app, "wa:acc:g2")
            .expect("a large group is a server")
            .channels,
        ["wa:acc:g2"]
    );
}

#[test]
fn a_community_notifies_by_its_servers_level_for_each_of_its_groups() {
    let mut app = app(vec![
        community("wa:acc:c1", "Orbit"),
        member("wa:acc:g1", "First", "wa:acc:c1", 1, 4),
    ]);
    let mut shown = |mention| {
        app.apply(Event::Notify(selixyyap_model::chat::Notification {
            room: "wa:acc:g1".into(),
            author: "Bob".into(),
            body: "Lorem".into(),
            avatar: None,
            mention,
        }))
        .iter()
        .any(|effect| matches!(effect, Effect::Notify(_)))
    };
    assert!(!shown(false), "mentions only until chosen");
    assert!(shown(true));
}
