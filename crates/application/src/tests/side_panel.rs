use super::*;
use selixyyap_model::bridges::{BridgeCommand, BridgeEvent, PersonInfo};

const FRIEND: &str = "wa:acc:friend@s.whatsapp.net";
const CLUB: &str = "wa:acc:club@g.us";

fn app_with(rooms: Vec<ChatRoom>) -> Application {
    let mut app = Application::default();
    app.apply(Event::Bridge(BridgeEvent::Rooms(rooms)));
    app
}

fn room(id: &str, direct: bool, members: u64) -> ChatRoom {
    ChatRoom {
        thread_owner: None,
        network: Network::of(id),
        ..preview_room(id, "Sam", direct, members)
    }
}

fn asked(effects: &[Effect], wanted: &BridgeCommand) -> bool {
    effects
        .iter()
        .any(|effect| matches!(effect, Effect::Backend(Command::Bridge(command)) if command == wanted))
}

fn person(app: &mut Application, info: PersonInfo) {
    app.apply(Event::Bridge(BridgeEvent::Person {
        room: FRIEND.into(),
        info: Ok(info),
    }));
}

#[test]
fn a_one_to_one_asks_for_the_person_and_shows_the_status() {
    let mut app = app_with(vec![room(FRIEND, true, 2)]);
    app.dispatch(Action::ShowProfilePanel(true));
    let effects = app.dispatch(Action::Open(FRIEND.into()));
    assert!(asked(&effects, &BridgeCommand::Person(FRIEND.into())));
    assert!(app.state.one_to_one().is_some(), "the card has its panel");
    person(
        &mut app,
        PersonInfo {
            handle: "+33 6 00 00 00 00".into(),
            about: "Disponible".into(),
            ..Default::default()
        },
    );
    let profile = &app.state.panel_profile.as_ref().expect("the card").profile;
    assert_eq!(profile.name, "Sam");
    assert_eq!(profile.handle, "+33 6 00 00 00 00");
    assert_eq!(profile.bio, "Disponible");
}

#[test]
fn a_field_the_messenger_did_not_give_stays_empty() {
    let mut app = app_with(vec![room(FRIEND, true, 2)]);
    app.dispatch(Action::ShowProfilePanel(true));
    app.dispatch(Action::Open(FRIEND.into()));
    person(&mut app, PersonInfo::default());
    let profile = &app.state.panel_profile.as_ref().expect("the card").profile;
    assert!(profile.handle.is_empty() && profile.bio.is_empty() && profile.last_seen.is_empty());
    assert_eq!(profile.presence, None);
}

#[test]
fn a_group_asks_for_its_members_and_an_error_is_shown_not_awaited() {
    let mut app = app_with(vec![room(CLUB, true, 3)]);
    let effects = app.dispatch(Action::Open(CLUB.into()));
    assert!(asked(&effects, &BridgeCommand::Members(CLUB.into())));
    assert!(app.state.lists_members());
    app.apply(Event::Members {
        room: CLUB.into(),
        members: Err("The messenger couldn't say."),
    });
    assert!(matches!(app.state.members, Some(Err(_))));
}
