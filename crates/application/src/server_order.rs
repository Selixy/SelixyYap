use super::*;
#[cfg(feature = "discord")]
use selixyyap_model::chat::{ServerFolder, ServerListEntry};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerDrop {
    Before(String),
    After(String),
    Into(String),
    Archive,
}

impl Application {
    pub fn server_draggable(&self, id: &str) -> bool {
        #[cfg(feature = "discord")]
        return (self.state.discord_online || Network::of(id).is_bridged())
            && !self.state.preview
            && !self.state.is_archived(id)
            && listed(&self.server_list(), id).is_some();
        #[cfg(not(feature = "discord"))]
        return {
            let _ = id;
            false
        };
    }

    pub fn server_drop(&self, dragged: &str, onto: &str, lower: bool) -> Option<ServerDrop> {
        #[cfg(feature = "discord")]
        if self.server_draggable(dragged) {
            return drop_on(&self.server_list(), dragged, onto, lower);
        }
        let _ = (dragged, onto, lower);
        None
    }

    pub(super) fn move_server(&mut self, server: String, drop: ServerDrop) -> Vec<Effect> {
        if drop == ServerDrop::Archive {
            return self.drop_archive(&server);
        }
        #[cfg(feature = "discord")]
        if self.server_draggable(&server)
            && let Some(entries) = moved(self.server_list(), &server, &drop)
        {
            let changed = discord_part(&entries) != discord_part(&self.server_list());
            if (changed || !Network::of(&server).is_bridged()) && !self.state.discord_online {
                return vec![];
            }
            let places = group_places(&entries);
            let moved_groups = places
                .iter()
                .any(|(id, place)| self.state.group_places.get(id) != Some(place));
            let mut effects = vec![];
            if moved_groups {
                self.state.group_places.extend(places);
                effects = self.show_lists();
            }
            if changed || !Network::of(&server).is_bridged() {
                effects.extend(self.send_list(entries));
            }
            return effects;
        }
        let _ = (server, drop);
        vec![]
    }

    #[cfg(feature = "discord")]
    pub(super) fn server_list(&self) -> Vec<ServerListEntry> {
        let mut list: Vec<ServerListEntry> = Vec::new();
        for server in self
            .state
            .servers
            .iter()
            .filter(|server| server.discord || server.is_group())
        {
            match list.last_mut() {
                Some(last) if server.folder.is_some() && last.folder == server.folder => {
                    last.servers.push(server.id.clone());
                }
                _ => list.push(ServerListEntry {
                    folder: server.folder.clone(),
                    servers: vec![server.id.clone()],
                }),
            }
        }
        list
    }
}

#[cfg(feature = "discord")]
pub(super) fn listed(list: &[ServerListEntry], id: &str) -> Option<(usize, Option<usize>)> {
    list.iter().enumerate().find_map(|(entry, listed)| {
        if listed.folder.as_ref().is_some_and(|folder| folder.id == id) {
            return Some((entry, None));
        }
        let place = listed.servers.iter().position(|server| server == id)?;
        Some((entry, Some(place)))
    })
}

#[cfg(feature = "discord")]
fn in_folder(list: &[ServerListEntry], onto: &str) -> bool {
    listed(list, onto).is_some_and(|(entry, place)| place.is_some() && list[entry].folder.is_some())
}

#[cfg(feature = "discord")]
fn may_drop(list: &[ServerListEntry], dragged: &str, onto: &str, combine: bool) -> bool {
    let (Some((_, from)), Some(_)) = (listed(list, dragged), listed(list, onto)) else {
        return false;
    };
    let folder = from.is_none();
    let inside = in_folder(list, onto);
    let groups = Network::of(dragged).is_bridged() && Network::of(onto).is_bridged();
    dragged != onto
        && !(folder && inside)
        && !(combine && (folder || inside || groups))
}

#[cfg(feature = "discord")]
pub(super) fn discord_part(list: &[ServerListEntry]) -> Vec<ServerListEntry> {
    list.iter()
        .map(|entry| ServerListEntry {
            folder: entry.folder.clone(),
            servers: entry
                .servers
                .iter()
                .filter(|server| !Network::of(server).is_bridged())
                .cloned()
                .collect(),
        })
        .filter(|entry| !entry.servers.is_empty())
        .collect()
}

#[cfg(feature = "discord")]
fn group_places(list: &[ServerListEntry]) -> Vec<(String, GroupPlace)> {
    let mut places = Vec::new();
    let mut before = String::new();
    for entry in list {
        for server in &entry.servers {
            if Network::of(server).is_bridged() {
                places.push((
                    server.clone(),
                    GroupPlace {
                        after: before.clone(),
                        folder: entry.folder.as_ref().map(|folder| folder.id.clone()),
                    },
                ));
            }
            before = server.clone();
        }
    }
    places
}

#[cfg(feature = "discord")]
fn drop_on(list: &[ServerListEntry], dragged: &str, onto: &str, lower: bool) -> Option<ServerDrop> {
    let (entry, place) = listed(list, onto)?;
    let own = onto.to_owned();
    let drop = if !lower {
        ServerDrop::Before(own)
    } else if in_folder(list, onto) {
        if place? + 1 != list[entry].servers.len() {
            return None;
        }
        ServerDrop::After(own)
    } else {
        ServerDrop::Into(own)
    };
    may_drop(list, dragged, onto, matches!(drop, ServerDrop::Into(_))).then_some(drop)
}

#[cfg(feature = "discord")]
fn moved(
    mut list: Vec<ServerListEntry>,
    dragged: &str,
    drop: &ServerDrop,
) -> Option<Vec<ServerListEntry>> {
    let (ServerDrop::Before(onto) | ServerDrop::After(onto) | ServerDrop::Into(onto)) = drop
    else {
        return None;
    };
    if !may_drop(&list, dragged, onto, matches!(drop, ServerDrop::Into(_))) {
        return None;
    }
    let source = pluck(&mut list, dragged)?;
    let (entry, place) = listed(&list, onto)?;
    let after = usize::from(matches!(drop, ServerDrop::After(_)));
    match place {
        _ if matches!(drop, ServerDrop::Into(_)) && list[entry].folder.is_none() => {
            list[entry] = ServerListEntry {
                folder: Some(ServerFolder {
                    id: new_folder_id(&list),
                    name: None,
                    color: None,
                }),
                servers: vec![onto.to_owned(), dragged.to_owned()],
            };
        }
        _ if matches!(drop, ServerDrop::Into(_)) => list[entry].servers.extend(source.servers),
        Some(place) if list[entry].folder.is_some() => {
            list[entry]
                .servers
                .insert(place + after, dragged.to_owned());
        }
        _ => list.insert(entry + after, source),
    }
    list.retain(|entry| !entry.servers.is_empty());
    Some(list)
}

#[cfg(feature = "discord")]
pub(super) fn pluck(list: &mut Vec<ServerListEntry>, id: &str) -> Option<ServerListEntry> {
    let (entry, place) = listed(list, id)?;
    let Some(place) = place else {
        return Some(list.remove(entry));
    };
    list[entry].servers.remove(place);
    Some(ServerListEntry {
        folder: None,
        servers: vec![id.to_owned()],
    })
}

#[cfg(feature = "discord")]
pub(super) fn new_folder_id(list: &[ServerListEntry]) -> String {
    loop {
        let id = format!("discord-folder:{}", rand::random::<u32>());
        if listed(list, &id).is_none() {
            return id;
        }
    }
}
