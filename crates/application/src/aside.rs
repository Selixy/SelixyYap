use super::*;

#[derive(Clone, Debug, Default)]
pub struct Aside {
    pub room: String,
    pub ready: bool,
    pub messages: Arc<Vec<Arc<ChatMessage>>>,
    pub loading_history: bool,
    pub history_start: bool,
    pub history_failed: bool,
    pub seen: Option<String>,
}

impl AppState {
    pub fn aside_room(&self) -> Option<&ChatRoom> {
        let aside = self.aside.as_ref()?;
        self.rooms
            .iter()
            .map(Arc::as_ref)
            .find(|room| room.id == aside.room)
    }

    pub fn aside_draft(&self) -> &str {
        self.aside
            .as_ref()
            .and_then(|aside| self.drafts.get(&aside.room))
            .map_or("", String::as_str)
    }

    pub fn aside_compose(&self) -> Option<&Compose> {
        self.compose.get(&self.aside.as_ref()?.room)
    }

    pub fn aside_staged(&self) -> &[chat::Staged] {
        self.aside
            .as_ref()
            .and_then(|aside| self.staged.get(&aside.room))
            .map_or(&[], Vec::as_slice)
    }

    pub fn aside_can_attach(&self) -> bool {
        self.aside.as_ref().is_some_and(|aside| {
            self.can_write_in(&aside.room)
                && !self.preview
                && self.aside_staged().len() < chat::MAX_FILES
        })
    }

    pub fn aside_drop_refusal(&self, paths: &[PathBuf]) -> Option<chat::Refusal> {
        let limit = self.aside_room().map_or(0, |room| room.upload_limit);
        chat::Refusal::of(paths, self.aside_staged().len(), limit)
    }

    pub fn shows_room(&self, room: &str) -> bool {
        self.selected.as_deref() == Some(room)
            || self.aside.as_ref().is_some_and(|aside| aside.room == room)
    }

    pub fn room_of(&self, item: &str) -> Option<&String> {
        match &self.aside {
            Some(aside) if aside.messages.iter().any(|message| message.item == item) => {
                Some(&aside.room)
            }
            _ => self.selected.as_ref(),
        }
    }

    pub fn can_write_in(&self, room: &str) -> bool {
        let ready = match &self.aside {
            Some(aside) if aside.room == room => aside.ready,
            _ => self.selected.as_deref() == Some(room) && self.room_ready,
        };
        !self.busy
            && ready
            && self
                .rooms
                .iter()
                .find(|listed| listed.id == room)
                .is_some_and(|listed| self.writable(listed))
    }

    pub fn reacts_in(&self, room: &str) -> Reacts {
        let ready = match &self.aside {
            Some(aside) if aside.room == room => aside.ready,
            _ => self.selected.as_deref() == Some(room) && self.room_ready,
        };
        match self.rooms.iter().find(|listed| listed.id == room) {
            Some(listed) if ready && !self.busy => self.reactable(listed),
            _ => Reacts::None,
        }
    }

    pub fn can_send_in(&self, room: &str) -> bool {
        let draft = self.drafts.get(room).map_or("", String::as_str);
        let staged = self
            .staged
            .get(room)
            .is_some_and(|staged| !staged.is_empty());
        self.can_write_in(room) && self.sending.is_none() && (!draft.trim().is_empty() || staged)
    }
}

impl Application {
    pub(super) fn open_aside(&mut self, room: String) -> Vec<Effect> {
        if self.state.selected.as_ref() == Some(&room)
            || self
                .state
                .aside
                .as_ref()
                .is_some_and(|aside| aside.room == room)
        {
            return vec![];
        }
        match self.state.rooms.iter().find(|listed| listed.id == room) {
            Some(listed) if listed.parent.is_some() => self.show_aside(room),
            Some(_) => self.open(room, false),
            None => self.open_thread(room, true),
        }
    }

    pub(super) fn show_aside(&mut self, room: String) -> Vec<Effect> {
        self.state.new_thread = None;
        self.let_go_unread();
        let seen = self
            .state
            .rooms
            .iter()
            .find(|listed| listed.id == room)
            .and_then(|listed| listed.last_read.clone());
        self.state.aside = Some(Aside {
            room: room.clone(),
            seen,
            ..Default::default()
        });
        self.aside_visible.clear();
        vec![Effect::Backend(Command::Aside(Some(room)))]
    }

    pub(super) fn close_aside(&mut self) -> Vec<Effect> {
        self.pending_aside = None;
        self.first_message = None;
        if self.state.aside.take().is_none() {
            return vec![];
        }
        self.let_go_unread();
        self.aside_visible.clear();
        vec![Effect::Backend(Command::Aside(None))]
    }

    pub(super) fn expand_aside(&mut self) -> Vec<Effect> {
        let Some(room) = self.state.aside.as_ref().map(|aside| aside.room.clone()) else {
            return vec![];
        };
        let mut effects = self.close_aside();
        effects.extend(self.open(room, false));
        effects
    }

    pub(super) fn aside_earlier(&mut self) -> Vec<Effect> {
        let Some(aside) = self.state.aside.as_mut() else {
            return vec![];
        };
        if !aside.ready || aside.loading_history || aside.history_start || self.state.busy {
            return vec![];
        }
        aside.loading_history = true;
        aside.history_failed = false;
        vec![Effect::Backend(Command::Earlier(aside.room.clone()))]
    }

    pub(super) fn aside_timeline(&mut self, mut messages: Vec<Arc<ChatMessage>>) -> Vec<Effect> {
        if self.state.hide_blocked {
            messages.retain(|message| !message.blocked);
        }
        let Some(aside) = self.state.aside.as_mut() else {
            return vec![];
        };
        if let Some(first) = aside.messages.first()
            && !messages.iter().any(|message| message.item == first.item)
        {
            aside.history_start = false;
        }
        aside.ready = true;
        if aside.seen.is_none() {
            aside.seen = messages.last().map(|newest| newest.item.clone());
        }
        aside.messages = Arc::new(messages);
        let room = aside.room.clone();
        let mut effects = self.mark_aside_read();
        if self.first_message.take_if(|first| *first == room).is_some() {
            effects.extend(self.send_in(room));
        }
        effects
    }

    pub(super) fn aside_history(&mut self, direction: chat::Direction, history: chat::History) {
        let Some(aside) = self.state.aside.as_mut() else {
            return;
        };
        if direction != chat::Direction::Earlier {
            return;
        }
        aside.loading_history = false;
        match history {
            chat::History::Loaded { start, .. } => aside.history_start = start,
            chat::History::Failed => aside.history_failed = true,
        }
    }

    pub(super) fn mark_aside_read(&self) -> Vec<Effect> {
        match (self.state.aside.as_ref(), self.state.aside_room()) {
            (Some(aside), Some(room))
                if aside.ready
                    && (room.unread > 0 || room.mentions > 0)
                    && self.held_unread.as_ref() != Some(&room.id) =>
            {
                vec![Effect::Backend(Command::MarkRead {
                    room: room.id.clone(),
                    sync: self.state.sync_discord_reads,
                })]
            }
            _ => vec![],
        }
    }

    pub(super) fn send_aside(&mut self) -> Vec<Effect> {
        match self.state.aside.as_ref().map(|aside| aside.room.clone()) {
            Some(room) => self.send_in(room),
            None => vec![],
        }
    }
}
