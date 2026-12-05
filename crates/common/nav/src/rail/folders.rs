// Les serveurs du rail, seuls ou par dossier, dans leur ordre.

use std::sync::Arc;

use selixyyap_core::{
    application::AppState,
    chat::{ChatServer, ServerFolder},
};

pub const FOLDER_COLOR: u32 = 0x58_65_f2;
pub const FOLDER_PREVIEW: usize = 4;
const NAMED: usize = 3;

pub enum RailGroup<'a> {
    Server(&'a Arc<ChatServer>),
    Folder(&'a ServerFolder, Vec<&'a Arc<ChatServer>>),
}

pub fn rail_groups(state: &AppState) -> Vec<RailGroup<'_>> {
    let mut groups = Vec::new();
    let mut servers = state.servers.iter().peekable();
    while let Some(server) = servers.next() {
        let Some(folder) = server.folder.as_ref() else {
            groups.push(RailGroup::Server(server));
            continue;
        };
        let mut inside = vec![server];
        while let Some(next) = servers.next_if(|next| next.folder.as_ref() == Some(folder)) {
            inside.push(next);
        }
        groups.push(RailGroup::Folder(folder, inside));
    }
    groups
}

pub fn folder_name(folder: &ServerFolder, inside: &[&Arc<ChatServer>]) -> String {
    folder.name.clone().unwrap_or_else(|| {
        let mut names: Vec<_> = inside
            .iter()
            .take(NAMED)
            .map(|server| server.name.as_str())
            .collect();
        if inside.len() > NAMED {
            names.push("…");
        }
        names.join(", ")
    })
}
