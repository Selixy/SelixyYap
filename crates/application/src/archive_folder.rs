use super::{server_order::ServerDrop, *};
#[cfg(feature = "discord")]
use super::server_order::{listed, new_folder_id, pluck};
#[cfg(feature = "discord")]
use selixyyap_model::chat::{ServerFolder, ServerListEntry};

pub const ARCHIVE_FOLDER: &str = "Archives";

impl AppState {
    pub fn is_archive_folder(&self, folder: &selixyyap_model::chat::ServerFolder) -> bool {
        self.archive_folder.as_deref() == Some(folder.id.as_str())
            || folder.name.as_deref() == Some(ARCHIVE_FOLDER)
    }

    pub(super) fn in_archive_folder(&self, server: &ChatServer) -> bool {
        server
            .folder
            .as_ref()
            .is_some_and(|folder| self.is_archive_folder(folder))
    }
}

impl Application {
    pub fn server_drop_archive(&self, dragged: &str) -> Option<ServerDrop> {
        #[cfg(feature = "discord")]
        if self.server_draggable(dragged)
            && self.state.servers.iter().any(|server| server.id == dragged)
        {
            return Some(ServerDrop::Archive);
        }
        let _ = dragged;
        None
    }

    pub(super) fn drop_archive(&mut self, server: &str) -> Vec<Effect> {
        if self.server_drop_archive(server).is_none() {
            return vec![];
        }
        self.archive(server.to_owned(), true)
    }

    #[cfg(feature = "discord")]
    pub(super) fn discord_folder_archive(&self, id: &str, archived: bool) -> bool {
        self.state.discord_online
            && self.state.servers.iter().any(|server| {
                server.discord
                    && server.id == id
                    && (archived || self.state.in_archive_folder(server))
            })
    }
}

#[cfg(feature = "discord")]
impl Application {
    pub(super) fn archive_discord_server(&mut self, id: &str, archived: bool) -> Vec<Effect> {
        let mut list = self.server_list();
        let Some(source) = pluck(&mut list, id) else {
            return vec![];
        };
        if archived {
            self.put_in_archive(&mut list, id);
        } else {
            list.push(source);
        }
        self.send_list(list)
    }

    pub(super) fn migrate_archived_servers(&mut self) -> Vec<Effect> {
        if !self.state.discord_online || self.state.preview {
            return vec![];
        }
        let held: Vec<String> = self
            .state
            .servers
            .iter()
            .filter(|server| server.discord && self.state.in_archive_folder(server))
            .map(|server| server.id.clone())
            .collect();
        let before = self.state.archived.len();
        self.state.archived.retain(|id| !held.contains(id));
        let waiting: Vec<String> = self
            .state
            .servers
            .iter()
            .filter(|server| server.discord && self.state.archived.contains(&server.id))
            .map(|server| server.id.clone())
            .collect();
        if self.state.archived.len() != before {
            self.state.people_changed();
        }
        if waiting.is_empty() || self.archive_sent {
            return vec![];
        }
        self.archive_sent = true;
        let mut list = self.server_list();
        for id in &waiting {
            pluck(&mut list, id);
            self.put_in_archive(&mut list, id);
        }
        self.send_list(list)
    }

    fn put_in_archive(&mut self, list: &mut Vec<ServerListEntry>, id: &str) {
        let held = list.iter().position(|entry| {
            entry
                .folder
                .as_ref()
                .is_some_and(|folder| self.state.is_archive_folder(folder))
        });
        if let Some(held) = held {
            list[held].servers.push(id.to_owned());
            return;
        }
        let folder = self
            .state
            .archive_folder
            .clone()
            .filter(|folder| listed(list, folder).is_none())
            .unwrap_or_else(|| new_folder_id(list));
        self.state.archive_folder = Some(folder.clone());
        list.push(ServerListEntry {
            folder: Some(ServerFolder {
                id: folder,
                name: Some(ARCHIVE_FOLDER.to_owned()),
                color: None,
            }),
            servers: vec![id.to_owned()],
        });
    }

    pub(super) fn send_list(&self, mut list: Vec<ServerListEntry>) -> Vec<Effect> {
        list.retain(|entry| !entry.servers.is_empty());
        list.sort_by_key(|entry| {
            entry
                .folder
                .as_ref()
                .is_some_and(|folder| self.state.is_archive_folder(folder))
        });
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::SetServerList {
                entries: super::server_order::discord_part(&list),
            },
        ))]
    }
}
