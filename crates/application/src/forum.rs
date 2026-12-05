use std::collections::HashMap;

use super::*;
use selixyyap_model::chat::{ForumTag, ListedThread, PostStarter, PostStarters};
use threads::ThreadList;

const CARDS: usize = 25;
const STARTERS_PER_ASK: usize = 10;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ForumView {
    pub list: ThreadList,
    pub by_creation: Option<bool>,
    pub starters: HashMap<String, Option<PostStarter>>,
    asking: Vec<String>,
    stalled: bool,
    shown: usize,
    read: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ForumPosts {
    pub active: Vec<ForumPost>,
    pub older: Vec<ForumPost>,
    pub found: Option<Option<Result<Vec<ForumPost>, String>>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ForumPost {
    pub thread: ListedThread,
    pub tags: Vec<ForumTag>,
    pub starter: Option<Option<PostStarter>>,
    pub new: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ForumInfo {
    pub tags: Vec<ForumTag>,
    pub by_creation: bool,
    pub require_tag: bool,
    pub reaction: Option<chat::ShownEmoji>,
}

impl ForumView {
    pub fn loading(&self) -> bool {
        self.list.loading || !self.asking.is_empty()
    }

    pub fn wants_more(&self, cards: usize) -> bool {
        self.list.search.is_none() && (self.list.more || cards > self.shown)
    }
}

impl AppState {
    pub fn forum(&self) -> Option<&ForumView> {
        self.forum
            .as_ref()
            .filter(|forum| self.selected.as_ref() == Some(&forum.list.room))
    }
}

impl Application {
    pub(super) fn show_forum(&mut self, room: String) -> Vec<Effect> {
        let archived = self.may(&room, chat::Permission::ReadHistory);
        let (list, mut effects) = ThreadList::open(room.clone(), archived);
        self.state.forum = Some(ForumView {
            list,
            shown: CARDS,
            read: self.forum_read(&room),
            ..ForumView::default()
        });
        effects.push(Effect::Backend(Command::Discord(
            DiscordCommand::ViewForum { room },
        )));
        effects.extend(self.ask_starters());
        effects
    }

    pub(super) fn close_forum(&mut self) -> Vec<Effect> {
        match self.state.forum.take() {
            Some(_) => vec![Effect::Backend(Command::Discord(
                DiscordCommand::CloseThreads,
            ))],
            None => vec![],
        }
    }

    pub(super) fn search_posts(&mut self, query: String) -> Vec<Effect> {
        match self.state.forum.as_mut() {
            Some(forum) => forum.list.search(query),
            None => vec![],
        }
    }

    pub(super) fn sort_posts(&mut self, by_creation: Option<bool>) {
        if let Some(forum) = self.state.forum.as_mut() {
            forum.by_creation = by_creation;
        }
    }

    pub(super) fn more_posts(&mut self) -> Vec<Effect> {
        let active = self.forum_posts().map_or(0, |posts| posts.active.len());
        let Some(forum) = self.state.forum.as_mut() else {
            return vec![];
        };
        forum.shown += CARDS;
        forum.stalled = false;
        let mut effects = vec![];
        if forum.shown > active {
            effects.extend(forum.list.more());
        }
        effects.extend(self.ask_starters());
        effects
    }

    pub(super) fn forum_page_came(
        &mut self,
        room: String,
        query: Option<String>,
        offset: u32,
        result: Result<(Vec<ListedThread>, bool), String>,
        starters: PostStarters,
    ) -> Vec<Effect> {
        let Some(forum) = self
            .state
            .forum
            .as_mut()
            .filter(|forum| forum.list.room == room)
        else {
            return vec![];
        };
        forum.starters.extend(starters);
        forum.list.came(query, offset, result);
        self.ask_starters()
    }

    pub(super) fn posts_came(
        &mut self,
        room: String,
        result: Result<PostStarters, String>,
    ) -> Vec<Effect> {
        let Some(forum) = self
            .state
            .forum
            .as_mut()
            .filter(|forum| forum.list.room == room)
        else {
            return vec![];
        };
        let asked = std::mem::take(&mut forum.asking);
        match result {
            Ok(starters) => {
                for post in asked {
                    forum.starters.entry(post).or_insert(None);
                }
                forum.starters.extend(starters);
            }
            Err(error) => {
                tracing::debug!(%error, "a forum's first messages didn't come");
                forum.stalled = true;
            }
        }
        self.ask_starters()
    }

    pub(super) fn ask_starters(&mut self) -> Vec<Effect> {
        let wanted: Vec<String> = match self.state.forum.as_ref() {
            Some(forum) if forum.asking.is_empty() && !forum.stalled => {
                let posts = self.forum_posts().unwrap_or_default();
                posts
                    .active
                    .iter()
                    .chain(&posts.older)
                    .take(forum.shown)
                    .filter(|post| post.starter.is_none())
                    .take(STARTERS_PER_ASK)
                    .map(|post| post.thread.room.clone())
                    .collect()
            }
            _ => return vec![],
        };
        let Some(forum) = self.state.forum.as_mut().filter(|_| !wanted.is_empty()) else {
            return vec![];
        };
        forum.asking.clone_from(&wanted);
        vec![Effect::Backend(Command::Discord(DiscordCommand::Posts {
            room: forum.list.room.clone(),
            posts: wanted,
        }))]
    }

    pub fn forum_posts(&self) -> Option<ForumPosts> {
        let forum = self.state.forum()?;
        let info = self.forum_info(&forum.list.room).unwrap_or_default();
        let sections = self.sections(&forum.list);
        let post = |thread: &ListedThread| ForumPost {
            tags: info
                .tags
                .iter()
                .filter(|tag| thread.tags.contains(&tag.id))
                .cloned()
                .collect(),
            starter: forum.starters.get(&thread.room).cloned(),
            new: !thread.archived && !thread.opened && created(thread) > forum.read,
            thread: thread.clone(),
        };
        let mut active: Vec<_> = sections
            .joined
            .iter()
            .chain(&sections.other)
            .map(post)
            .collect();
        let order = |post: &ForumPost| match info.by_creation {
            true => created(&post.thread),
            false => post.thread.last,
        };
        active.sort_by_key(|post| (!post.thread.pinned, std::cmp::Reverse(order(post))));
        let found = forum.list.search.as_ref().map(|search| {
            search
                .found
                .as_ref()
                .map(|found| found.clone().map(|found| found.iter().map(post).collect()))
        });
        Some(ForumPosts {
            active,
            older: sections.older.iter().map(post).collect(),
            found,
        })
    }

    pub fn forum_info(&self, room: &str) -> Option<ForumInfo> {
        #[cfg(feature = "discord")]
        if let Some((server, Some(channel), _)) = self.discord_place(room)
            && let Some(forum) = server
                .server
                .channel(channel)
                .and_then(|channel| channel.forum.as_deref())
        {
            return Some(ForumInfo {
                tags: discord::forum_tags(forum),
                by_creation: self
                    .state
                    .forum
                    .as_ref()
                    .filter(|view| view.list.room == room)
                    .and_then(|view| view.by_creation)
                    .unwrap_or(forum.by_creation),
                require_tag: forum.require_tag,
                reaction: forum.reaction.as_ref().map(discord::shown_emoji),
            });
        }
        let _ = room;
        None
    }

    fn forum_read(&self, room: &str) -> u64 {
        #[cfg(feature = "discord")]
        if let Some((server, Some(channel), _)) = self.discord_place(room)
            && let Some(channel) = server.channel(channel)
        {
            return channel.marks.last_read;
        }
        let _ = room;
        0
    }
}

fn created(thread: &ListedThread) -> u64 {
    thread
        .room
        .rsplit(':')
        .next()
        .and_then(|id| id.parse().ok())
        .unwrap_or_default()
}
