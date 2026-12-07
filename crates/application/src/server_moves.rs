// Where a server or folder's menu may move it on the rail.
use super::*;
#[cfg(feature = "discord")]
use selixyyap_model::chat::ServerListEntry;

#[derive(Debug, PartialEq, Eq)]
pub struct ServerMoves {
    pub folders: Vec<(String, Option<ServerDrop>)>,
    pub out: Option<ServerDrop>,
    pub ends: Option<(Option<ServerDrop>, Option<ServerDrop>)>,
    pub inside: bool,
}

impl Application {
    pub fn server_moves(&self, id: &str) -> Option<ServerMoves> {
        #[cfg(feature = "discord")]
        if self.server_draggable(id) {
            return moves(&self.server_list(), id);
        }
        let _ = id;
        None
    }
}

#[cfg(feature = "discord")]
fn moves(list: &[ServerListEntry], id: &str) -> Option<ServerMoves> {
    let (entry, place) = server_order::listed(list, id)?;
    let parent = list[entry].folder.as_ref().filter(|_| place.is_some());
    let siblings: Vec<&str> = match parent {
        Some(_) => list[entry].servers.iter().map(String::as_str).collect(),
        None => list.iter().filter_map(tile).collect(),
    };
    let ends = (siblings.len() > 1).then(|| {
        let first = siblings.first().filter(|first| **first != id);
        let last = siblings.last().filter(|last| **last != id);
        (
            first.map(|first| ServerDrop::Before((*first).to_owned())),
            last.map(|last| ServerDrop::After((*last).to_owned())),
        )
    });
    let folders: Vec<_> = list
        .iter()
        .filter(|_| place.is_some())
        .filter_map(|entry| entry.folder.as_ref())
        .map(|folder| {
            let elsewhere = parent.is_none_or(|parent| parent.id != folder.id);
            let into = elsewhere.then(|| ServerDrop::Into(folder.id.clone()));
            (folder.id.clone(), into)
        })
        .collect();
    (!folders.is_empty() || ends.is_some()).then(|| ServerMoves {
        folders,
        out: parent.map(|folder| ServerDrop::After(folder.id.clone())),
        ends,
        inside: parent.is_some(),
    })
}

#[cfg(feature = "discord")]
fn tile(entry: &ServerListEntry) -> Option<&str> {
    match &entry.folder {
        Some(folder) => Some(folder.id.as_str()),
        None => entry.servers.first().map(String::as_str),
    }
}
