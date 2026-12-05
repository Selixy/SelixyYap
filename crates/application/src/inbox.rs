use std::sync::Arc;

use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InboxTab {
    #[default]
    Unreads,
    Mentions,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mention {
    pub room: String,
    pub message: Arc<chat::ChatMessage>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inbox {
    pub tab: InboxTab,
    pub mentions: Vec<Mention>,
    pub loading: bool,
    pub error: Option<String>,
}

impl AppState {
    pub fn room_server(&self, room: &str) -> Option<&ChatServer> {
        let (guild, _) = discord::parse_room(room)?;
        let id = discord::server_id(guild);
        self.servers
            .iter()
            .find(|server| server.id == id)
            .map(|server| server.as_ref())
    }

    pub fn inbox_rooms(&self, mentions_only: bool) -> impl Iterator<Item = &ChatRoom> {
        self.rooms
            .iter()
            .map(|room| room.as_ref())
            .filter(|room| !room.request && !room.unlisted)
            .filter(move |room| {
                room.mentions > 0 || (!mentions_only && room.unread > 0 && !room.muted)
            })
    }
}

impl Application {
    pub(super) fn open_inbox(&mut self) -> Vec<Effect> {
        self.state.inbox = Some(Inbox {
            loading: true,
            ..Inbox::default()
        });
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::RecentMentions,
        ))]
    }

    pub(super) fn show_inbox_tab(&mut self, tab: InboxTab) {
        if let Some(inbox) = self.state.inbox.as_mut() {
            inbox.tab = tab;
        }
    }

    pub(super) fn close_inbox(&mut self) {
        self.state.inbox = None;
    }

    pub(super) fn open_from_inbox(&mut self, room: String, item: Option<String>) -> Vec<Effect> {
        self.close_inbox();
        match item {
            Some(item) => self.jump_in_room(room, item),
            None => self.dispatch(Action::Open(room)),
        }
    }

    pub(super) fn mark_inbox_read(&mut self) -> Vec<Effect> {
        let rooms: Vec<String> = self
            .state
            .inbox_rooms(false)
            .map(|room| room.id.clone())
            .collect();
        rooms
            .into_iter()
            .flat_map(|room| self.mark_read(room))
            .collect()
    }

    pub(super) fn delete_mention(&mut self, item: String) -> Vec<Effect> {
        let Some(inbox) = self.state.inbox.as_mut() else {
            return vec![];
        };
        inbox.mentions.retain(|mention| mention.message.item != item);
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::DeleteMention { item },
        ))]
    }

    pub(super) fn mentions_came(&mut self, result: Result<Vec<chat::SearchHit>, String>) {
        let Some(inbox) = self.state.inbox.as_mut() else {
            return;
        };
        inbox.loading = false;
        match result {
            Ok(hits) => {
                inbox.mentions = hits
                    .into_iter()
                    .map(|hit| Mention {
                        room: hit.room,
                        message: Arc::new(hit.message),
                    })
                    .collect();
                inbox.error = None;
            }
            Err(error) => inbox.error = Some(error),
        }
    }
}
