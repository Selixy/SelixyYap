// Les serveurs du rail, seuls ou par dossier, dans leur ordre.

use std::sync::Arc;

use selixyyap_core::{
    application::AppState,
    chat::{ChatServer, ServerFolder},
};

pub const FOLDER_COLOR: u32 = 0x58_65_f2;
pub const FOLDER_PREVIEW: usize = 4;
const NAMES_BUDGET: usize = 64;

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

fn listed_names<'a>(names: impl ExactSizeIterator<Item = &'a str>) -> String {
    let total = names.len();
    let mut left = NAMES_BUDGET;
    let mut kept = Vec::new();
    for name in names {
        let length = name.encode_utf16().count();
        if length < left || kept.is_empty() {
            kept.push(name);
            left = left.saturating_sub(length);
        }
    }
    let more = if kept.len() < total { ", ..." } else { "" };
    format!("{}{more}", kept.join(", "))
}

pub fn folder_name(folder: &ServerFolder, inside: &[&Arc<ChatServer>]) -> String {
    folder
        .name
        .clone()
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| listed_names(inside.iter().map(|server| server.name.as_str())))
}

#[cfg(test)]
mod tests {
    use super::listed_names;

    #[test]
    fn skips_a_name_past_the_budget_and_keeps_a_later_one() {
        let names = [
            "Abc Backend",
            "Arts et Technologies de l'Image / INREV - Interpromos",
            "Abc - intensifs",
        ];
        assert_eq!(
            listed_names(names.into_iter()),
            "Abc Backend, Abc - intensifs, ..."
        );
        assert_eq!(listed_names(["1 am", "6 a.m"].into_iter()), "1 am, 6 a.m");
    }
}
