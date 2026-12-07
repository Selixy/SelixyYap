use super::*;
use selixyyap_model::chat::ServerListEntry;
use selixyyap_discord::{marked::MarkedServer, service::Status, settings::Folder};

const GAMES: &str = "discord-folder:7";

pub(super) fn rail(status: Status) -> Application {
    let server = |id: &str, name: &str| MarkedServer {
        server: Arc::new(
            selixyyap_discord::ready::server(&serde_json::json!({"id": id, "name": name})).unwrap(),
        ),
        marks: Default::default(),
    };
    let mut app = Application::default();
    app.apply(discord_event(selixyyap_discord::service::Snapshot {
        status,
        user_id: Some("1".into()),
        servers: vec![
            server("10", "Alpha"),
            server("20", "Bravo"),
            server("30", "Charlie"),
            server("40", "Delta"),
        ],
        folders: vec![Folder {
            id: "7".into(),
            name: Some("Games".into()),
            color: Some(0xff0000),
            servers: vec!["30".into(), "40".into()],
        }],
        ..Default::default()
    }));
    app
}

pub(super) fn id(raw: &str) -> String {
    format!("discord:{raw}")
}

pub(super) fn moved(
    app: &mut Application,
    dragged: &str,
    drop: ServerDrop,
) -> Option<Vec<(Option<String>, Vec<String>)>> {
    let effects = app.dispatch(Action::MoveServer {
        server: dragged.into(),
        drop,
    });
    let [Effect::Backend(Command::Discord(DiscordCommand::SetServerList { entries }))] =
        &effects[..]
    else {
        assert!(effects.is_empty(), "something else than a move");
        return None;
    };
    Some(
        entries
            .iter()
            .map(|entry: &ServerListEntry| {
                let folder = entry.folder.as_ref().map(|folder| folder.id.clone());
                let servers = entry.servers.iter().map(|id| id.replace("discord:", ""));
                (folder, servers.collect())
            })
            .collect(),
    )
}

fn list(entries: &[(Option<&str>, &[&str])]) -> Vec<(Option<String>, Vec<String>)> {
    entries
        .iter()
        .map(|(folder, servers)| {
            (
                folder.map(str::to_owned),
                servers.iter().map(|id| (*id).to_owned()).collect(),
            )
        })
        .collect()
}

#[test]
fn a_tile_dropped_on_lands_by_the_half_of_the_tile_it_is_dropped_on() {
    let app = rail(Status::Online);
    let (alpha, bravo, charlie, delta) = (id("10"), id("20"), id("30"), id("40"));
    let drop = |dragged: &str, onto: &str, lower| app.server_drop(dragged, onto, lower);
    assert_eq!(
        drop(&alpha, &bravo, false),
        Some(ServerDrop::Before(bravo.clone()))
    );
    assert_eq!(
        drop(&alpha, &bravo, true),
        Some(ServerDrop::Into(bravo.clone())),
        "onto a server, a folder of the two"
    );
    assert_eq!(
        drop(&alpha, GAMES, true),
        Some(ServerDrop::Into(GAMES.into())),
        "into a folder"
    );
    assert_eq!(drop(&alpha, &alpha, false), None, "not on itself");
    assert_eq!(
        drop(&alpha, &charlie, false),
        Some(ServerDrop::Before(charlie.clone())),
        "among a folder's servers"
    );
    assert_eq!(drop(&alpha, &charlie, true), None, "not in its first half");
    assert_eq!(
        drop(&alpha, &delta, true),
        Some(ServerDrop::After(delta.clone())),
        "after a folder's last"
    );
    assert_eq!(
        drop(GAMES, &bravo, false),
        Some(ServerDrop::Before(bravo.clone())),
        "a folder beside servers"
    );
    assert_eq!(drop(GAMES, &bravo, true), None, "a folder joins none");
    assert_eq!(drop(GAMES, &charlie, false), None, "not into a folder");
    assert_eq!(
        drop(&charlie, GAMES, true),
        Some(ServerDrop::Into(GAMES.into()))
    );
}

#[test]
fn a_server_moves_by_the_list_asked_of_discord() {
    let (alpha, bravo, charlie, delta) = (id("10"), id("20"), id("30"), id("40"));
    let mut app = rail(Status::Online);
    assert_eq!(
        moved(&mut app, &alpha, ServerDrop::After(bravo.clone())),
        Some(list(&[
            (None, &["20"]),
            (None, &["10"]),
            (Some(GAMES), &["30", "40"]),
        ]))
    );
    assert_eq!(
        moved(&mut app, &delta, ServerDrop::Before(alpha.clone())),
        Some(list(&[
            (None, &["40"]),
            (None, &["10"]),
            (None, &["20"]),
            (Some(GAMES), &["30"]),
        ])),
        "out of its folder"
    );
    assert_eq!(
        moved(&mut app, &alpha, ServerDrop::Into(GAMES.into())),
        Some(list(
            &[(None, &["20"]), (Some(GAMES), &["30", "40", "10"]),]
        ))
    );
    assert_eq!(
        moved(&mut app, &alpha, ServerDrop::Before(delta.clone())),
        Some(list(
            &[(None, &["20"]), (Some(GAMES), &["30", "10", "40"]),]
        )),
        "into a folder among its servers"
    );
    let _ = (bravo, charlie);
}

#[test]
fn a_server_dropped_on_another_makes_a_folder_of_the_two_and_a_folder_moves_whole() {
    let (alpha, bravo) = (id("10"), id("20"));
    let mut app = rail(Status::Online);
    let made = moved(&mut app, &alpha, ServerDrop::Into(bravo.clone())).expect("a move");
    let (folder, servers) = &made[0];
    assert_eq!(
        servers,
        &["20", "10"],
        "the one dropped on, then the one dropped"
    );
    let folder = folder.as_deref().expect("a folder");
    assert!(folder.starts_with("discord-folder:") && folder != GAMES);
    assert_eq!(
        made[1],
        (Some(GAMES.into()), vec!["30".into(), "40".into()])
    );

    assert_eq!(
        moved(&mut app, GAMES, ServerDrop::Before(alpha.clone())),
        Some(list(&[
            (Some(GAMES), &["30", "40"]),
            (None, &["10"]),
            (None, &["20"]),
        ]))
    );
    assert_eq!(
        moved(&mut app, GAMES, ServerDrop::After(bravo)),
        Some(list(&[
            (None, &["10"]),
            (None, &["20"]),
            (Some(GAMES), &["30", "40"]),
        ])),
        "where it already is"
    );
}

#[test]
fn what_is_asked_of_discord_is_each_servers_id_and_each_folders_settings() {
    let mut app = rail(Status::Online);
    let effects = app.dispatch(Action::MoveServer {
        server: id("10"),
        drop: ServerDrop::Before(id("30")),
    });
    let [Effect::Backend(Command::Discord(DiscordCommand::SetServerList { entries }))] =
        &effects[..]
    else {
        panic!("not a move");
    };
    assert_eq!(
        selixyyap_protocol_discord::discord::server_list_folders(entries),
        [
            Folder {
                servers: vec!["20".into()],
                ..Default::default()
            },
            Folder {
                id: "7".into(),
                name: Some("Games".into()),
                color: Some(0xff0000),
                servers: vec!["10".into(), "30".into(), "40".into()],
            },
        ]
    );
}

#[test]
fn nothing_moves_where_it_may_not() {
    let (alpha, bravo, charlie) = (id("10"), id("20"), id("30"));
    let mut offline = rail(Status::Connecting);
    assert!(!offline.server_draggable(&alpha));
    assert_eq!(offline.server_drop(&alpha, &bravo, false), None);
    assert_eq!(
        moved(&mut offline, &alpha, ServerDrop::Before(bravo.clone())),
        None
    );

    let mut app = rail(Status::Online);
    assert!(app.server_draggable(&alpha) && app.server_draggable(GAMES));
    assert!(!app.server_draggable("discord:99"), "not on the rail");
    assert!(!app.server_draggable("@alice:test"), "not Discord's");
    assert_eq!(
        moved(&mut app, &alpha, ServerDrop::Before(alpha.clone())),
        None
    );
    assert_eq!(moved(&mut app, GAMES, ServerDrop::Before(charlie)), None);
    assert_eq!(moved(&mut app, GAMES, ServerDrop::Into(bravo)), None);
    assert_eq!(
        moved(&mut app, &alpha, ServerDrop::Before("discord:99".into())),
        None
    );
}
