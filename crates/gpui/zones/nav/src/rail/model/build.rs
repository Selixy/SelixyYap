use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

use selixyyap_core::{
    application::AppState,
    chat::{ChatRoom, ChatServer, ServerFolder},
};
use selixyyap_look::server_initials;
use selixyyap_nav::{
    FOLDER_COLOR, FOLDER_PREVIEW, Marks, RailGroup, direct_waiting, folder_name, rail_groups,
    rooms_by_id, server_marks, waiting_directs,
};

use super::{Activity, Group, Kind, Preview, Row, Tile, activity::server_activity};

fn direct_tiles(state: &AppState) -> impl Iterator<Item = Row> {
    waiting_directs(state).map(|room| {
        Row::Tile(Tile {
            id: room.id.clone(),
            name: room.name.clone().into(),
            icon: room.avatar.clone(),
            kind: Kind::Direct,
            marks: Marks {
                selected: false,
                unread: true,
                mentions: direct_waiting(room),
            },
            unavailable: false,
            group: None,
            activity: Activity::default(),
        })
    })
}

fn server_tile(
    rooms: &HashMap<&str, &Arc<ChatRoom>>,
    server: &ChatServer,
    marks: Marks,
    group: Option<Group>,
) -> Tile {
    Tile {
        id: server.id.clone(),
        name: server.name.clone().into(),
        icon: server.icon.clone(),
        kind: server
            .source()
            .filter(|_| server.is_group())
            .map_or(Kind::Server, Kind::Group),
        marks,
        unavailable: server.unavailable,
        group,
        activity: server_activity(rooms, server),
    }
}

fn folder_tile(
    folder: &ServerFolder,
    inside: &[&Arc<ChatServer>],
    marks: Marks,
    open: bool,
) -> Tile {
    let preview = inside
        .iter()
        .take(FOLDER_PREVIEW)
        .map(|server| Preview {
            name: server_initials(&server.name).into(),
            icon: server.icon.clone(),
        })
        .collect();
    Tile {
        id: folder.id.clone(),
        name: folder_name(folder, inside).into(),
        icon: None,
        kind: Kind::Folder {
            open,
            tint: folder.color.unwrap_or(FOLDER_COLOR),
            preview,
        },
        marks,
        unavailable: false,
        group: None,
        activity: Activity::default(),
    }
}

fn folder_rows(
    state: &AppState,
    rooms: &HashMap<&str, &Arc<ChatRoom>>,
    folder: &ServerFolder,
    inside: &[&Arc<ChatServer>],
    open: bool,
) -> Vec<Row> {
    let marked: Vec<_> = inside
        .iter()
        .map(|server| (server, server_marks(state, rooms, server)))
        .collect();
    let all = marked
        .iter()
        .fold(Marks::default(), |all, (_, one)| all.merged(*one));
    let tint = folder.color.unwrap_or(FOLDER_COLOR);
    let mut head = folder_tile(folder, inside, all, open);
    if open {
        head.group = Some(Group {
            tint,
            head: true,
            last: marked.is_empty(),
        });
    }
    let mut rows = vec![Row::Tile(head)];
    if open {
        let count = marked.len();
        rows.extend(marked.into_iter().enumerate().map(|(at, (server, marks))| {
            let group = Group {
                tint,
                head: false,
                last: at + 1 == count,
            };
            Row::Tile(server_tile(rooms, server, marks, Some(group)))
        }));
    }
    rows
}

pub(crate) fn rail_rows(state: &AppState, open_folders: &BTreeSet<String>) -> Vec<Row> {
    let mut rows: Vec<Row> = direct_tiles(state).collect();
    if !rows.is_empty() {
        rows.push(Row::Divider);
    }
    let rooms = rooms_by_id(state);
    for group in rail_groups(state) {
        match group {
            RailGroup::Server(server) => {
                let marks = server_marks(state, &rooms, server);
                rows.push(Row::Tile(server_tile(&rooms, server, marks, None)));
            }
            RailGroup::Folder(folder, inside) => {
                let open = open_folders.contains(&folder.id);
                rows.extend(folder_rows(state, &rooms, folder, &inside, open));
            }
        }
    }
    if state.discord_online || state.preview {
        rows.push(Row::Add);
    }
    rows
}
