use super::*;
use selixyyap_model::bridges::BridgeEvent;
use selixyyap_model::chat::{Notification, NotificationChange, NotifyLevel, ServerListEntry};
use selixyyap_model::network::LARGE_GROUP;
use selixyyap_discord::{marked::MarkedServer, service::Status, settings::Folder};

pub(super) const TEAM: &str = "wa:acc:team@g.us";
pub(super) const CLUB: &str = "ms:acc:club";
pub(super) const GAMES: &str = "discord-folder:7";

pub(super) fn group(id: &str, name: &str) -> ChatRoom {
    ChatRoom {
        thread_owner: None,
        network: Network::of(id),
        members: LARGE_GROUP + 1,
        ..preview_room(id, name, false, LARGE_GROUP + 1)
    }
}

pub(super) fn small(id: &str, name: &str) -> ChatRoom {
    ChatRoom {
        thread_owner: None,
        network: Network::of(id),
        ..preview_room(id, name, true, 4)
    }
}

pub(super) fn rail() -> Application {
    let server = |id: &str, name: &str| MarkedServer {
        server: Arc::new(
            selixyyap_discord::ready::server(&serde_json::json!({"id": id, "name": name})).unwrap(),
        ),
        marks: Default::default(),
    };
    let mut app = Application::default();
    app.apply(discord_event(selixyyap_discord::service::Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        servers: vec![
            server("10", "Alpha"),
            server("20", "Bravo"),
            server("30", "Charlie"),
        ],
        folders: vec![Folder {
            id: "7".into(),
            name: Some("Games".into()),
            color: None,
            servers: vec!["30".into()],
        }],
        ..Default::default()
    }));
    app.apply(Event::Bridge(BridgeEvent::Rooms(vec![
        group(TEAM, "Team"),
        group(CLUB, "Club"),
        small("wa:acc:friends", "Friends"),
    ])));
    app
}

fn order(app: &Application) -> Vec<String> {
    app.state.servers.iter().map(|server| server.id.clone()).collect()
}

fn notice(room: &str, mention: bool) -> Event {
    Event::Notify(Notification {
        room: room.into(),
        author: "Bob".into(),
        body: "Lorem".into(),
        avatar: None,
        mention,
    })
}

#[test]
fn a_large_group_is_a_server_and_not_a_dm() {
    let app = rail();
    let ids = order(&app);
    assert!(ids.contains(&TEAM.to_owned()) && ids.contains(&CLUB.to_owned()));
    assert!(!ids.contains(&"wa:acc:friends".to_owned()), "a small group stays a DM");
    let team = app.state.servers.iter().find(|server| server.id == TEAM).expect("Team");
    assert_eq!((team.name.as_str(), team.channels.clone()), ("Team", vec![TEAM.to_owned()]));
    assert!(team.is_group() && !team.discord);
    let dms: Vec<&str> = app
        .state
        .rooms
        .iter()
        .filter(|room| room.direct)
        .map(|room| room.id.as_str())
        .collect();
    assert!(dms.contains(&"wa:acc:friends"));
    assert!(!dms.contains(&TEAM));
}

#[test]
fn opening_the_server_opens_its_one_channel() {
    let mut app = rail();
    app.dispatch(Action::Navigate(Navigation::Server(TEAM.into())));
    assert_eq!(app.state.navigation, Navigation::Server(TEAM.into()));
    assert_eq!(app.state.selected.as_deref(), Some(TEAM));
    app.dispatch(Action::Navigate(Navigation::DirectMessages));
    app.dispatch(Action::Open(CLUB.into()));
    assert_eq!(app.state.navigation, Navigation::Server(CLUB.into()), "a ping opens its server");
}

#[test]
fn unread_and_mentions_mark_the_server_by_its_level() {
    let mut app = rail();
    let mut room = group(TEAM, "Team");
    room.unread = 5;
    room.mentions = 1;
    app.apply(Event::Bridge(BridgeEvent::Rooms(vec![room, group(CLUB, "Club")])));
    let team = app.state.rooms.iter().find(|room| room.id == TEAM).expect("Team's room");
    assert_eq!((team.unread, team.mentions), (5, 1));
    let server = app.state.servers.iter().find(|server| server.id == TEAM).expect("Team");
    assert!(server.muted && !server.silent, "mentions only by default: messages don't mark it");
    app.dispatch(Action::ChangeNotifications {
        place: TEAM.into(),
        change: NotificationChange::Level(Some(NotifyLevel::All)),
    });
    let server = app.state.servers.iter().find(|server| server.id == TEAM).expect("Team");
    assert!(!server.muted, "every message marks it");
    app.dispatch(Action::ChangeNotifications {
        place: TEAM.into(),
        change: NotificationChange::Level(Some(NotifyLevel::Nothing)),
    });
    let server = app.state.servers.iter().find(|server| server.id == TEAM).expect("Team");
    assert!(server.silent, "nothing marks it, mentions included");
}

fn shown_in(app: &mut Application, room: &str) -> bool {
    app.apply(notice(room, false))
        .iter()
        .any(|effect| matches!(effect, Effect::Notify(_)))
}

#[test]
fn the_level_filters_the_notification() {
    let mut app = rail();
    let shown = |app: &mut Application, mention| {
        app.apply(notice(TEAM, mention))
            .iter()
            .any(|effect| matches!(effect, Effect::Notify(_)))
    };
    assert!(!shown(&mut app, false), "mentions only by default");
    assert!(shown(&mut app, true), "a mention gets through");
    let level = |app: &mut Application, level| {
        app.dispatch(Action::ChangeNotifications {
            place: TEAM.into(),
            change: NotificationChange::Level(level),
        });
    };
    level(&mut app, Some(NotifyLevel::All));
    assert!(shown(&mut app, false), "all messages");
    level(&mut app, Some(NotifyLevel::Nothing));
    assert!(!shown(&mut app, true), "nothing, a mention included");
    level(&mut app, None);
    assert!(!shown(&mut app, false), "back to the default");
    assert!(
        shown_in(&mut app, "wa:acc:friends"),
        "a small group or DM notifies as ever"
    );
}

#[test]
fn the_menu_offers_reading_and_the_levels_and_marks_the_group_read() {
    let mut app = rail();
    let mut room = group(TEAM, "Team");
    room.unread = 3;
    app.apply(Event::Bridge(BridgeEvent::Rooms(vec![room, group(CLUB, "Club")])));
    let choices = app.menu_choices(TEAM);
    assert!(choices.contains(&MenuChoice::MarkRead));
    assert!(choices.contains(&MenuChoice::ServerNotifications));
    assert!(!choices.contains(&MenuChoice::MuteServer) && !choices.contains(&MenuChoice::LeaveServer));
    let known = app.server_notifications(TEAM).expect("its levels");
    assert!(known.local && known.own.inherited == NotifyLevel::Mentions);
    let effects = app.dispatch(Action::MarkRead(TEAM.into()));
    assert!(effects
        .iter()
        .any(|effect| matches!(effect, Effect::Backend(Command::MarkRead { room, .. }) if room == TEAM)));
}

pub(super) fn asked(effects: &[Effect]) -> Option<Vec<(Option<String>, Vec<String>)>> {
    effects.iter().find_map(|effect| match effect {
        Effect::Backend(Command::Discord(DiscordCommand::SetServerList { entries })) => Some(
            entries
                .iter()
                .map(|entry: &ServerListEntry| {
                    (
                        entry.folder.as_ref().map(|folder| folder.id.clone()),
                        entry.servers.clone(),
                    )
                })
                .collect(),
        ),
        _ => None,
    })
}

#[test]
fn a_group_server_is_dragged_and_stays_on_this_device() {
    let mut app = rail();
    let (alpha, bravo) = ("discord:10".to_owned(), "discord:20".to_owned());
    assert!(app.server_draggable(TEAM));
    assert_eq!(
        app.server_drop(TEAM, &alpha, false),
        Some(ServerDrop::Before(alpha.clone()))
    );
    let effects = app.dispatch(Action::MoveServer {
        server: TEAM.into(),
        drop: ServerDrop::Before(alpha.clone()),
    });
    assert_eq!(asked(&effects), None, "Discord hears nothing of a group's place");
    assert_eq!(order(&app)[0], TEAM, "it shows first");
    let effects = app.dispatch(Action::MoveServer {
        server: TEAM.into(),
        drop: ServerDrop::After(bravo.clone()),
    });
    assert_eq!(asked(&effects), None);
    let ids = order(&app);
    let team = ids.iter().position(|id| id == TEAM).expect("Team");
    assert_eq!(ids[team - 1], bravo, "right after Bravo");
    assert_eq!(app.state.group_places[TEAM].after, bravo);
}

#[test]
fn no_id_of_another_network_reaches_discord() {
    let mut app = rail();
    let (alpha, charlie) = ("discord:10".to_owned(), "discord:30".to_owned());
    let all_discord = |entries: &Vec<(Option<String>, Vec<String>)>| {
        entries
            .iter()
            .flat_map(|(_, servers)| servers)
            .all(|id| id.starts_with("discord:"))
    };
    let effects = app.dispatch(Action::MoveServer {
        server: TEAM.into(),
        drop: ServerDrop::Into(GAMES.into()),
    });
    assert_eq!(asked(&effects), None, "joining a folder changes no Discord list");
    assert_eq!(app.state.group_places[TEAM].folder.as_deref(), Some(GAMES));
    let team = app.state.servers.iter().find(|server| server.id == TEAM).expect("Team");
    assert_eq!(team.folder.as_ref().map(|folder| folder.id.as_str()), Some(GAMES));
    let effects = app.dispatch(Action::MoveServer {
        server: alpha.clone(),
        drop: ServerDrop::Before(TEAM.into()),
    });
    let entries = asked(&effects).expect("a Discord server moved");
    assert!(all_discord(&entries), "only Discord's ids: {entries:?}");
    assert_eq!(entries.last().expect("Games").0.as_deref(), Some(GAMES));
    let effects = app.dispatch(Action::MoveServer {
        server: CLUB.into(),
        drop: ServerDrop::Into(charlie.clone()),
    });
    assert_eq!(asked(&effects), None);
    let effects = app.dispatch(Action::MoveServer {
        server: CLUB.into(),
        drop: ServerDrop::Into(TEAM.into()),
    });
    assert!(effects.is_empty(), "two groups make no folder");
}

#[test]
fn a_group_dropped_on_a_discord_server_makes_a_folder_of_discords_alone() {
    let mut app = rail();
    let effects = app.dispatch(Action::MoveServer {
        server: TEAM.into(),
        drop: ServerDrop::Into("discord:20".into()),
    });
    let entries = asked(&effects).expect("a folder is new to Discord");
    let made = entries
        .iter()
        .find(|(folder, _)| folder.as_deref().is_some_and(|id| id != GAMES))
        .expect("the new folder");
    assert_eq!(made.1, vec!["discord:20".to_owned()], "the group is left out");
    assert!(app.state.group_places[TEAM].folder.is_some());
}

#[test]
fn places_that_name_a_gone_server_put_the_group_last() {
    let mut app = rail();
    app.state.group_places.insert(
        TEAM.into(),
        GroupPlace {
            after: "discord:99".into(),
            folder: None,
        },
    );
    app.dispatch(Action::SetGroupLayout {
        places: app.state.group_places.clone(),
        notify: Default::default(),
    });
    let ids = order(&app);
    assert!(ids.iter().position(|id| id == TEAM) > ids.iter().position(|id| id == "discord:30"));
}
