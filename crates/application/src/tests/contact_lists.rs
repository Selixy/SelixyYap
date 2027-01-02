use selixyyap_model::network::stand_ins;
use super::{
    contacts::{friend, messenger_room},
    *,
};
use selixyyap_model::bridges::BridgeCommand;
use selixyyap_model::social::Ask;

#[test]
fn friends_are_discords_and_the_messengers_contacts_without_plain_conversations() {
    let mut app = connected();
    app.state.friends = vec![friend("1", "Lorem")];
    app.apply(Event::Rooms(RoomIndex {
        rooms: vec![
            messenger_room("wa:acc:ipsum", "Ipsum", true),
            messenger_room("wa:acc:dolor", "Dolor", false),
            preview_room("wa:acc:sit", "Sit", true, 5),
        ],
        servers: vec![],
    }));
    let names: Vec<_> = app
        .state
        .friends_listed()
        .into_iter()
        .map(|known| known.name)
        .collect();
    assert_eq!(names, ["Lorem", "Ipsum"]);
    assert_eq!(app.state.known_people().len(), 3);
}

#[test]
fn social_asks_reach_the_sidecar_for_a_messenger_only() {
    let mut app = connected();
    let blocked = app.dispatch(Action::Social(Ask::Block {
        network: stand_ins::WA,
        user: "wa:acc:ipsum".into(),
        blocked: true,
    }));
    assert!(matches!(
        blocked.as_slice(),
        [Effect::Backend(Command::Bridge(BridgeCommand::Block {
            network: stand_ins::WA,
            ..
        }))]
    ));
    let accepted = app.dispatch(Action::Social(Ask::Answer {
        network: stand_ins::MS,
        id: "r1".into(),
        accept: false,
    }));
    assert!(matches!(
        accepted.as_slice(),
        [Effect::Backend(Command::Bridge(
            BridgeCommand::RequestDecline { .. }
        ))]
    ));
    let discord = app.dispatch(Action::Social(Ask::Befriend {
        network: Network::Discord,
        user: "1".into(),
    }));
    assert!(discord.is_empty());
}
