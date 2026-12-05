use super::*;
use selixyyap_model::chat::ListedThread;

const THREAD_PAGE: u32 = 25;

pub const THREAD_NAME_LIMIT: usize = 100;
const DEFAULT_NAME: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadFrom {
    Message,
    List,
    ListEmpty,
    PlusButton,
}

impl ThreadFrom {
    fn location(self) -> &'static str {
        match self {
            Self::Message => "Message",
            Self::List => "Thread Browser Toolbar",
            Self::ListEmpty => "Thread Browser Empty State",
            Self::PlusButton => "Plus Button",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewThread {
    pub room: String,
    pub message: Option<String>,
    pub name: String,
    pub default_name: String,
    pub body: String,
    pub private: bool,
    pub can_private: bool,
    pub only_private: bool,
    pub starting: bool,
    pub error: Option<String>,
    pub leaving: bool,
    location: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThreadList {
    pub room: String,
    pub archived: Vec<ListedThread>,
    pub more: bool,
    pub next: u32,
    pub loading: bool,
    pub error: Option<String>,
    pub search: Option<ThreadSearch>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThreadSearch {
    pub query: String,
    pub found: Option<Result<Vec<ListedThread>, String>>,
}

impl ThreadList {
    pub(super) fn open(room: String, archived: bool) -> (Self, Vec<Effect>) {
        let list = Self {
            room: room.clone(),
            loading: archived,
            ..Self::default()
        };
        let effects = match archived {
            true => vec![Effect::Backend(Command::Discord(DiscordCommand::Threads {
                room,
                query: None,
                offset: 0,
            }))],
            false => vec![],
        };
        (list, effects)
    }

    pub(super) fn search(&mut self, query: String) -> Vec<Effect> {
        let query = query.trim().to_owned();
        if query.is_empty() {
            self.search = None;
            return vec![];
        }
        self.search = Some(ThreadSearch {
            query: query.clone(),
            found: None,
        });
        vec![Effect::Backend(Command::Discord(DiscordCommand::Threads {
            room: self.room.clone(),
            query: Some(query),
            offset: 0,
        }))]
    }

    pub(super) fn more(&mut self) -> Vec<Effect> {
        if !self.more || self.loading || self.search.is_some() {
            return vec![];
        }
        self.loading = true;
        self.error = None;
        vec![Effect::Backend(Command::Discord(DiscordCommand::Threads {
            room: self.room.clone(),
            query: None,
            offset: self.next,
        }))]
    }

    pub(super) fn came(
        &mut self,
        query: Option<String>,
        offset: u32,
        result: Result<(Vec<ListedThread>, bool), String>,
    ) {
        match query {
            Some(query) => {
                if let Some(search) = self.search.as_mut().filter(|search| search.query == query) {
                    search.found = Some(result.map(|(threads, _)| threads));
                }
            }
            None if self.loading && self.next == offset => {
                self.loading = false;
                match result {
                    Ok((threads, more)) => {
                        for thread in threads {
                            if !self.archived.iter().any(|known| known.room == thread.room) {
                                self.archived.push(thread);
                            }
                        }
                        self.more = more;
                        self.next = offset + THREAD_PAGE;
                    }
                    Err(error) => self.error = Some(error),
                }
            }
            None => {}
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ThreadSections {
    pub joined: Vec<ListedThread>,
    pub other: Vec<ListedThread>,
    pub older: Vec<ListedThread>,
}

impl ThreadSections {
    pub fn is_empty(&self) -> bool {
        self.joined.is_empty() && self.other.is_empty() && self.older.is_empty()
    }
}

impl AppState {
    pub fn threads_channel(&self) -> Option<&str> {
        let room = self.conversation_that(|can| can.threads)?;
        if room.direct || room.voice || !self.discord_online {
            return None;
        }
        let channel = room.parent.as_deref().unwrap_or(&room.id);
        let forum = room.forum
            || self
                .rooms
                .iter()
                .any(|listed| listed.id == channel && listed.forum);
        (!forum).then_some(channel)
    }

    pub fn thread_list(&self) -> Option<&ThreadList> {
        let room = self.threads_channel()?;
        self.threads.as_ref().filter(|list| list.room == room)
    }

    pub fn new_thread(&self) -> Option<&NewThread> {
        self.new_thread
            .as_ref()
            .filter(|form| self.selected.as_ref() == Some(&form.room))
    }
}

pub fn default_thread_name(message: &ChatMessage) -> String {
    let cut = |text: &str| -> String {
        if text.chars().count() <= DEFAULT_NAME {
            return text.to_owned();
        }
        let mut name = String::new();
        for word in text.split_whitespace() {
            let longer = match name.is_empty() {
                true => word.to_owned(),
                false => format!("{name} {word}"),
            };
            if longer.chars().count() > DEFAULT_NAME {
                break;
            }
            name = longer;
        }
        if name.is_empty() {
            name = text.chars().take(DEFAULT_NAME).collect();
        }
        name + "..."
    };
    if let Some(title) = message
        .embeds
        .iter()
        .map(|embed| embed.title.trim())
        .find(|title| !title.is_empty())
    {
        return cut(title);
    }
    let line = message
        .body
        .lines()
        .map(|line| line.trim_start_matches([' ', '#', '-']).trim())
        .find(|line| !line.is_empty());
    line.map_or_else(|| "Thread".to_owned(), cut)
}

impl Application {
    pub(super) fn show_threads(&mut self, shown: bool) -> Vec<Effect> {
        let mut effects = self.close_threads();
        let Some(room) = self
            .state
            .threads_channel()
            .filter(|_| shown)
            .map(str::to_owned)
        else {
            return effects;
        };
        self.state.pins = None;
        self.state.add_people = None;
        let archived = self.may(&room, chat::Permission::ReadHistory);
        let (list, asked) = ThreadList::open(room, archived);
        self.state.threads = Some(list);
        effects.extend(asked);
        effects
    }

    pub(super) fn close_threads(&mut self) -> Vec<Effect> {
        match self.state.threads.take() {
            Some(_) => vec![Effect::Backend(Command::Discord(
                DiscordCommand::CloseThreads,
            ))],
            None => vec![],
        }
    }

    pub(super) fn search_threads(&mut self, query: String) -> Vec<Effect> {
        self.state
            .threads
            .as_mut()
            .map_or_else(Vec::new, |list| list.search(query))
    }

    pub(super) fn more_threads(&mut self) -> Vec<Effect> {
        self.state
            .threads
            .as_mut()
            .map_or_else(Vec::new, ThreadList::more)
    }

    pub(super) fn threads_came(
        &mut self,
        room: String,
        query: Option<String>,
        offset: u32,
        result: Result<(Vec<ListedThread>, bool), String>,
        starters: chat::PostStarters,
    ) -> Vec<Effect> {
        if let Some(list) = self.state.threads.as_mut().filter(|list| list.room == room) {
            list.came(query, offset, result);
            return vec![];
        }
        self.forum_page_came(room, query, offset, result, starters)
    }

    pub fn thread_sections(&self) -> Option<ThreadSections> {
        Some(self.sections(self.state.thread_list()?))
    }

    pub(super) fn sections(&self, list: &ThreadList) -> ThreadSections {
        let mut sections = ThreadSections::default();
        let known = self.known_threads(&list.room);
        let reach = match (list.next, list.more) {
            (0, _) => None,
            (_, true) => list.archived.iter().map(|thread| thread.last).min(),
            (_, false) => Some(0),
        };
        for thread in &known {
            let section = match (thread.archived, thread.joined) {
                (false, true) => &mut sections.joined,
                (false, false) => &mut sections.other,
                (true, _) if reach.is_some_and(|reach| thread.last >= reach) => &mut sections.older,
                (true, _) => continue,
            };
            section.push(thread.clone());
        }
        for thread in &list.archived {
            if !known.iter().any(|known| known.room == thread.room) {
                sections.older.push(thread.clone());
            }
        }
        for section in [
            &mut sections.joined,
            &mut sections.other,
            &mut sections.older,
        ] {
            section.sort_by_key(|thread| std::cmp::Reverse(thread.last));
        }
        sections
    }

    pub fn thread_starts(&self, room: &str) -> (bool, bool) {
        #[cfg(feature = "discord")]
        if let Some((server, Some(channel), _)) = self.discord_place(room)
            && let Some(channel) = server
                .text_channels
                .iter()
                .find(|known| known.id == channel)
        {
            let public = self.may(room, chat::Permission::CreatePublicThreads)
                && self.may(room, chat::Permission::ReadHistory);
            let private =
                !channel.announcement && self.may(room, chat::Permission::CreatePrivateThreads);
            return (public, private);
        }
        let _ = room;
        (false, false)
    }

    pub fn can_start_threads(&self) -> bool {
        self.state.discord_online
            && self
                .state
                .conversation_that(|can| can.threads)
                .is_some_and(|room| !room.direct && !room.voice && room.parent.is_none())
            && self
                .state
                .selected
                .as_deref()
                .is_some_and(|room| self.thread_starts(room).0)
    }

    pub(super) fn open_new_thread(
        &mut self,
        message: Option<String>,
        from: ThreadFrom,
    ) -> Vec<Effect> {
        let room = match from {
            ThreadFrom::List | ThreadFrom::ListEmpty => {
                self.state.thread_list().map(|list| list.room.clone())
            }
            ThreadFrom::Message | ThreadFrom::PlusButton => self
                .state
                .selected_room()
                .filter(|room| room.parent.is_none())
                .map(|room| room.id.clone()),
        };
        let Some(room) = room.filter(|_| self.state.discord_online) else {
            return vec![];
        };
        let (public, private) = self.thread_starts(&room);
        let default_name = match &message {
            Some(item) => match self.state.messages.iter().find(|known| &known.item == item) {
                Some(found) if public && item.starts_with("d:") => default_thread_name(found),
                _ => return vec![],
            },
            None if public || private => String::new(),
            None => return vec![],
        };
        let mut effects = self.close_threads();
        if self.state.selected.as_ref() != Some(&room) {
            effects.extend(self.open(room.clone(), false));
        }
        effects.extend(self.close_aside());
        let mut body = String::new();
        if let Some(draft) = self
            .state
            .drafts
            .remove(&room)
            .filter(|draft| !draft.is_empty())
        {
            body = draft;
            effects.push(Effect::Backend(Command::SaveDraft {
                room: room.clone(),
                body: String::new(),
            }));
        }
        let only_private = message.is_none() && private && !public;
        self.state.new_thread = Some(NewThread {
            room,
            can_private: message.is_none() && private,
            only_private,
            private: only_private,
            message,
            default_name,
            body,
            location: from.location(),
            ..NewThread::default()
        });
        effects
    }

    pub(super) fn write_new_thread(&mut self, name: Option<String>, body: Option<String>) {
        let Some(form) = self.state.new_thread.as_mut().filter(|form| !form.starting) else {
            return;
        };
        if let Some(name) = name {
            form.name = name
                .replace(['\n', '\r'], " ")
                .chars()
                .take(THREAD_NAME_LIMIT)
                .collect();
        }
        if let Some(body) = body {
            form.body = body;
        }
        form.error = None;
    }

    pub(super) fn set_thread_private(&mut self, private: bool) {
        if let Some(form) = self
            .state
            .new_thread
            .as_mut()
            .filter(|form| form.can_private && !form.only_private && !form.starting)
        {
            form.private = private;
        }
    }

    pub(super) fn create_thread(&mut self) -> Vec<Effect> {
        let Some(form) = self.state.new_thread.as_mut().filter(|form| !form.starting) else {
            return vec![];
        };
        let name = match form.name.trim() {
            "" => form.default_name.clone(),
            name => name.to_owned(),
        };
        if name.is_empty() {
            form.error = Some("Thread Name is required".into());
            return vec![];
        }
        if form.body.trim().is_empty() {
            form.error = Some("Starter Message is required".into());
            return vec![];
        }
        form.starting = true;
        form.error = None;
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::StartThread {
                room: form.room.clone(),
                message: form.message.clone(),
                name,
                private: form.private,
                location: form.location,
            },
        ))]
    }

    pub(super) fn close_new_thread(&mut self, sure: bool) {
        let Some(form) = self.state.new_thread.as_mut().filter(|form| !form.starting) else {
            return;
        };
        let written = !form.name.trim().is_empty() || !form.body.trim().is_empty();
        if written && !sure {
            form.leaving = true;
        } else {
            self.state.new_thread = None;
        }
    }

    pub(super) fn thread_started(
        &mut self,
        room: String,
        result: Result<String, String>,
    ) -> Vec<Effect> {
        let Some(form) = self
            .state
            .new_thread
            .as_mut()
            .filter(|form| form.room == room && form.starting)
        else {
            return vec![];
        };
        match result {
            Ok(thread) => {
                let body = std::mem::take(&mut form.body);
                self.state.new_thread = None;
                self.state.drafts.insert(thread.clone(), body);
                self.first_message = Some(thread.clone());
                if self.state.rooms.iter().any(|listed| listed.id == thread) {
                    return self.open_aside(thread);
                }
                self.pending_aside = Some(thread);
                vec![]
            }
            Err(error) => {
                form.starting = false;
                form.error = Some(error);
                vec![]
            }
        }
    }

    fn known_threads(&self, room: &str) -> Vec<ListedThread> {
        #[cfg(feature = "discord")]
        if let Some((server, Some(channel), _)) = self.discord_place(room)
            && let Some(snapshot) = &self.discord
        {
            let names = snapshot.names.read();
            return server
                .threads()
                .filter(|thread| {
                    thread.parent.as_deref() == Some(channel)
                        && thread.marks.access != selixyyap_discord::ready::Access::Hidden
                })
                .filter_map(|thread| {
                    discord::listed_thread(server, &names, thread.channel, thread.marks)
                })
                .collect();
        }
        let _ = room;
        vec![]
    }
}
