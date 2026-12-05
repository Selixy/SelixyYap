use super::group_servers::{TEAM, asked, group, rail, small};
use super::*;
use selixyyap_model::bridges::BridgeCommand;
use selixyyap_model::chat::{GroupPlace, ServerFolder};

const COMMUNITY: &str = "wa:acc:c1";
const IN_COMMUNITY: &str = "wa:acc:g1";

fn archive_entry(effects: &[Effect]) -> Option<(Option<String>, Vec<String>)> {
    asked(effects)?.pop()
}

fn echo_folder(app: &mut Application, server: &str) {
    let found = app
        .state
        .servers
        .iter_mut()
        .find(|known| known.id == server)
        .expect("server");
    Arc::make_mut(found).folder = Some(ServerFolder {
        id: "discord-folder:99".into(),
        name: Some("Archives".into()),
        color: None,
    });
}

fn with_community() -> Application {
    let mut app = rail();
    let community = ChatRoom {
        thread_owner: None,
        group: GroupPlace {
            community: true,
            is_group: true,
            ..Default::default()
        },
        ..group(COMMUNITY, "Orbit")
    };
    let inside = ChatRoom {
        thread_owner: None,
        group: GroupPlace {
            parent: Some(COMMUNITY.into()),
            is_group: true,
            ..Default::default()
        },
        ..small(IN_COMMUNITY, "First")
    };
    let team = ChatRoom {
        thread_owner: None,
        group: GroupPlace {
            is_group: true,
            ..Default::default()
        },
        ..group(TEAM, "Team")
    };
    app.apply(Event::Bridge(selixyyap_model::bridges::BridgeEvent::Rooms(vec![
        community, inside, team,
    ])));
    app
}

#[test]
fn archiving_a_discord_server_puts_it_in_a_last_folder_named_archives_and_back() {
    let mut app = rail();
    let effects = app.dispatch(Action::Archive {
        id: "discord:10".into(),
        archived: true,
    });
    let (folder, servers) = archive_entry(&effects).expect("the list goes to Discord");
    assert_eq!(servers, ["discord:10"]);
    let folder = folder.expect("in a folder");
    assert_eq!(app.state.archive_folder.as_deref(), Some(folder.as_str()));
    let named = effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::Backend(Command::Discord(DiscordCommand::SetServerList { entries }))
                if entries.last().and_then(|entry| entry.folder.as_ref())
                    .is_some_and(|folder| folder.name.as_deref() == Some("Archives"))
        )
    });
    assert!(named, "named Archives, and last");
    echo_folder(&mut app, "discord:10");
    assert!(app.state.server_hidden("discord:10"), "not on the rail");
    assert_eq!(app.state.archived_items()[0].id, "discord:10");
    let effects = app.dispatch(Action::Archive {
        id: "discord:10".into(),
        archived: false,
    });
    let entries = asked(&effects).expect("the list goes to Discord");
    assert!(
        entries
            .iter()
            .all(|(folder, _)| folder.as_deref() != Some("discord-folder:99")),
        "out of the folder, which is gone: {entries:?}"
    );
    assert_eq!(entries.last().expect("last").1, ["discord:10"]);
}

#[test]
fn what_this_device_archived_of_discord_moves_to_the_folder_once() {
    let mut app = rail();
    app.dispatch(Action::SetArchived(vec!["discord:20".into()]));
    let effects = app.migrate_archived_servers();
    let (folder, servers) = archive_entry(&effects).expect("sent");
    assert!(folder.is_some());
    assert_eq!(servers, ["discord:20"]);
    assert!(app.migrate_archived_servers().is_empty(), "sent once");
}

#[test]
fn dropping_a_server_on_the_archives_tile_archives_it() {
    let mut app = with_community();
    assert_eq!(app.server_drop_archive(TEAM), Some(ServerDrop::Archive));
    assert_eq!(app.server_drop_archive("discord-folder:7"), None, "no folder");
    let effects = app.dispatch(Action::MoveServer {
        server: TEAM.into(),
        drop: ServerDrop::Archive,
    });
    assert!(effects.iter().any(|effect| matches!(
        effect,
        Effect::Backend(Command::Bridge(BridgeCommand::Archive { room, archived: true })) if room == TEAM
    )));
    assert!(app.state.is_archived(TEAM));
    let effects = app.dispatch(Action::MoveServer {
        server: "discord:10".into(),
        drop: ServerDrop::Archive,
    });
    assert!(archive_entry(&effects).is_some(), "a Discord server too");
}

#[test]
fn the_menu_archives_every_kind_of_server() {
    let app = with_community();
    for server in [TEAM, COMMUNITY, "discord:10"] {
        assert!(
            app.menu_choices(server).contains(&MenuChoice::Archive),
            "{server}"
        );
    }
}

#[test]
fn leaving_a_whatsapp_group_asks_then_tells_the_sidecar_and_the_server_goes() {
    let mut app = with_community();
    let choices = app.menu_choices(TEAM);
    assert!(choices.contains(&MenuChoice::LeaveGroup));
    assert!(app.menu_choices(COMMUNITY).contains(&MenuChoice::LeaveCommunity));
    assert!(app.menu_choices(IN_COMMUNITY).contains(&MenuChoice::LeaveGroup));
    assert!(app.dispatch(Action::AskLeaveGroup(TEAM.into())).is_empty());
    let dialog = app.state.leave.clone().expect("asks first");
    assert!(dialog.bridged && !dialog.community && dialog.name == "Team");
    let effects = app.dispatch(Action::Leave);
    assert!(effects.iter().any(|effect| matches!(
        effect,
        Effect::Backend(Command::Bridge(BridgeCommand::Leave { room })) if room == TEAM
    )));
    app.apply(Event::Left {
        place: TEAM.into(),
        result: Ok(()),
    });
    assert!(app.state.leave.is_none());
}

#[test]
fn leaving_a_community_asks_as_a_community() {
    let mut app = with_community();
    app.dispatch(Action::AskLeaveGroup(COMMUNITY.into()));
    let dialog = app.state.leave.clone().expect("asks first");
    assert!(dialog.bridged && dialog.community);
}

#[test]
fn no_leaving_for_a_messenger_that_cannot_and_no_one_to_one() {
    let mut app = rail();
    let club = ChatRoom {
        thread_owner: None,
        group: GroupPlace {
            is_group: true,
            ..Default::default()
        },
        ..group("ms:acc:club", "Club")
    };
    app.apply(Event::Bridge(selixyyap_model::bridges::BridgeEvent::Rooms(vec![club])));
    assert!(!app.menu_choices("ms:acc:club").contains(&MenuChoice::LeaveGroup));
    assert!(!app.menu_choices("wa:acc:friends").contains(&MenuChoice::LeaveGroup));
    assert!(app.dispatch(Action::AskLeaveGroup("ms:acc:club".into())).is_empty());
    assert!(app.state.leave.is_none());
}
