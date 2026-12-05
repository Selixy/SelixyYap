use super::*;
use selixyyap_model::chat::ChannelPlacement;
#[cfg(feature = "discord")]
use selixyyap_model::chat::Permission;
#[cfg(feature = "discord")]
use selixyyap_discord::marked::{MarkedChannel, MarkedServer};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Landing {
    Before(String),
    After(String),
    First(Option<String>),
    Last(Option<String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveSync {
    pub channel: String,
    pub category: String,
    pub(super) server: String,
    pub(super) room: String,
    pub(super) placements: Vec<ChannelPlacement>,
}

#[cfg(feature = "discord")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Category,
    Text,
    Voice,
}

#[cfg(feature = "discord")]
#[derive(Clone, Copy)]
struct Row<'a> {
    id: &'a str,
    kind: Kind,
    parent: Option<&'a str>,
}

impl Application {
    pub fn draggable(&self, room: &str) -> bool {
        if self.pinned_dm(room) {
            return true;
        }
        #[cfg(feature = "discord")]
        if let Some((server, Some(id), _)) = self.discord_place(room) {
            return self.drags(server, &kinds(server), id);
        }
        let _ = room;
        false
    }

    pub fn droppable(&self, shown: &[String], dragged: usize) -> Vec<bool> {
        if shown.get(dragged).is_some_and(|room| self.pinned_dm(room)) {
            return shown.iter().map(|room| self.pinned_dm(room)).collect();
        }
        #[cfg(feature = "discord")]
        if let Some((server, _, _)) = shown.get(dragged).and_then(|room| self.discord_place(room)) {
            let kinds = kinds(server);
            return (0..shown.len())
                .map(|onto| self.lands(server, &kinds, shown, dragged, onto).is_some())
                .collect();
        }
        let _ = dragged;
        vec![false; shown.len()]
    }

    pub fn landing(&self, shown: &[String], dragged: usize, onto: usize) -> Option<Landing> {
        #[cfg(feature = "discord")]
        if let Some((server, _, _)) = shown.get(dragged).and_then(|room| self.discord_place(room)) {
            return self.lands(server, &kinds(server), shown, dragged, onto);
        }
        let _ = (shown, dragged, onto);
        None
    }

    fn pinned_dm(&self, room: &str) -> bool {
        self.state.navigation == Navigation::DirectMessages
            && self.state.pinned.iter().any(|id| id == room)
    }

    #[cfg(feature = "discord")]
    fn drags(&self, server: &MarkedServer, kinds: &Kinds<'_>, id: &str) -> bool {
        if !self.state.discord_online
            || server.follows_only()
            || server.marks.notifications.of(id).pinned()
        {
            return false;
        }
        match kinds.get(id) {
            Some((Kind::Category, _)) => {
                self.may(&discord::server_id(&server.id), Permission::ManageChannels)
            }
            Some((_, parent)) => self.may(&manager(server, *parent), Permission::ManageChannels),
            None => false,
        }
    }

    #[cfg(feature = "discord")]
    fn lands(
        &self,
        server: &MarkedServer,
        kinds: &Kinds<'_>,
        shown: &[String],
        dragged: usize,
        onto: usize,
    ) -> Option<Landing> {
        let row = |at: usize| {
            let (guild, id) = discord::parse_room(shown.get(at)?)?;
            let &(kind, parent) = kinds.get(id).filter(|_| guild == server.id)?;
            Some(Row { id, kind, parent })
        };
        let room = |id: String| discord::room_id(&server.id, &id);
        let landing = match land(row, dragged, onto)? {
            Landing::Before(id) => Landing::Before(room(id)),
            Landing::After(id) => Landing::After(room(id)),
            Landing::First(id) => Landing::First(id.map(room)),
            Landing::Last(id) => Landing::Last(id.map(room)),
        };
        let (_, id) = discord::parse_room(&shown[dragged])?;
        self.may_land(server, kinds, id, &landing)
            .then_some(landing)
    }

    #[cfg(feature = "discord")]
    fn may_land(
        &self,
        server: &MarkedServer,
        kinds: &Kinds<'_>,
        id: &str,
        landing: &Landing,
    ) -> bool {
        let Some(&(kind, parent)) = kinds.get(id) else {
            return false;
        };
        if !self.drags(server, kinds, id) {
            return false;
        }
        let into = match landing {
            Landing::Before(other) | Landing::After(other) => {
                match raw(other).and_then(|other| kinds.get(other)) {
                    Some(&(theirs, parent))
                        if (theirs == Kind::Category) == (kind == Kind::Category) =>
                    {
                        parent
                    }
                    _ => return false,
                }
            }
            Landing::First(category) | Landing::Last(category) => {
                match category.as_deref().map(raw) {
                    _ if kind == Kind::Category => return false,
                    None => None,
                    Some(Some(category))
                        if kinds
                            .get(category)
                            .is_some_and(|(kind, _)| *kind == Kind::Category) =>
                    {
                        Some(category)
                    }
                    Some(_) => return false,
                }
            }
        };
        if kind == Kind::Category {
            return true;
        }
        let place = manager(server, into);
        self.may(&place, Permission::ManageChannels)
            && (into == parent || into.is_none() || self.may(&place, Permission::ViewChannel))
    }

    #[cfg_attr(
        not(feature = "discord"),
        allow(
            clippy::needless_pass_by_ref_mut,
            reason = "builds with Discord change it"
        )
    )]
    pub(super) fn move_channel(&mut self, room: String, landing: Landing) -> Vec<Effect> {
        #[cfg(feature = "discord")]
        if self.discord_place(&room).is_some_and(|(server, id, _)| {
            id.is_some_and(|id| self.may_land(server, &kinds(server), id, &landing))
        }) && let Some((server, placements)) = self.placements(&room, &landing)
            && !placements.is_empty()
        {
            let into = placements
                .iter()
                .find(|placement| placement.room == room)
                .and_then(|placement| placement.parent.clone())
                .flatten();
            if let Some(category) = into
                && self.asks_sync(&room, &category)
            {
                self.state.move_sync = Some(MoveSync {
                    channel: self.channel_title(&room),
                    category: self.channel_title(&category),
                    server,
                    room,
                    placements,
                });
                return vec![];
            }
            return vec![Effect::Backend(Command::Discord(
                DiscordCommand::MoveChannels {
                    server,
                    placements,
                    lock: None,
                },
            ))];
        }
        let _ = (room, landing);
        vec![]
    }

    pub(super) fn answer_move_sync(&mut self, sync: Option<bool>) -> Vec<Effect> {
        let Some(asked) = self.state.move_sync.take() else {
            return vec![];
        };
        let Some(sync) = sync else {
            return vec![];
        };
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::MoveChannels {
                server: asked.server,
                placements: asked.placements,
                lock: sync.then_some(asked.room),
            },
        ))]
    }

    #[cfg(feature = "discord")]
    fn asks_sync(&self, room: &str, category: &str) -> bool {
        self.may(room, Permission::ManageRoles)
            && self.may(category, Permission::ManageRoles)
            && !self.same_overwrites(room, category)
            && self
                .category_of(room)
                .is_none_or(|old| self.same_overwrites(room, &old))
    }

    #[cfg(feature = "discord")]
    fn placements(&self, room: &str, landing: &Landing) -> Option<(String, Vec<ChannelPlacement>)> {
        let (server, Some(dragged), _) = self.discord_place(room)? else {
            return None;
        };
        let kinds = kinds(server);
        let &(kind, _) = kinds.get(dragged)?;
        let key = |parent| order(server, parent);
        let mut placed = Vec::new();
        let mut numbered = |listed: &[(&str, Option<&str>, i64)],
                            moved: Option<(&str, Option<&str>)>| {
            for (at, &(id, _, position)) in listed.iter().enumerate() {
                let parent = moved
                    .filter(|(which, _)| *which == id)
                    .map(|(_, parent)| parent.map(str::to_owned));
                if position != at as i64 || parent.is_some() {
                    placed.push(selixyyap_discord::ready::Placement {
                        id: id.to_owned(),
                        position: at as i64,
                        parent,
                    });
                }
            }
        };
        if kind == Kind::Category {
            let shown = self.categories(&discord::server_id(&server.id));
            let mut categories: Vec<&str> = shown
                .iter()
                .filter_map(|category| raw(&category.id))
                .map(|id| {
                    server
                        .categories
                        .get_key_value(id)
                        .map(|(id, _)| id.as_str())
                })
                .collect::<Option<_>>()?;
            let from = categories.iter().position(|id| *id == dragged)?;
            categories.remove(from);
            let to = match landing {
                Landing::Before(other) => {
                    categories.iter().position(|id| Some(*id) == raw(other))?
                }
                Landing::After(other) => {
                    categories.iter().position(|id| Some(*id) == raw(other))? + 1
                }
                Landing::First(_) | Landing::Last(_) => return None,
            };
            categories.insert(to, server.categories.get_key_value(dragged)?.0.as_str());
            let listed: Vec<_> = categories
                .iter()
                .map(|id| (*id, None, server.categories[*id].position))
                .collect();
            numbered(&listed, None);
            let rank = |parent: Option<&str>| match parent
                .filter(|id| server.categories.contains_key(*id))
            {
                Some(id) => (
                    true,
                    categories
                        .iter()
                        .position(|known| *known == id)
                        .unwrap_or(usize::MAX),
                ),
                None => (false, 0),
            };
            for mut listed in [list(server.text_channels()), list(server.voice_channels())] {
                listed.sort_by_key(|(_, parent, _)| rank(*parent));
                numbered(&listed, None);
            }
        } else {
            let mut listed = match kind {
                Kind::Voice => list(server.voice_channels()),
                _ => list(server.text_channels()),
            };
            let from = listed.iter().position(|(id, _, _)| *id == dragged)?;
            let (_, was, position) = listed.remove(from);
            let index = |other: &str| listed.iter().position(|(id, _, _)| Some(*id) == raw(other));
            let (to, parent) = match landing {
                Landing::Before(other) => (index(other)?, listed[index(other)?].1),
                Landing::After(other) => (index(other)? + 1, listed[index(other)?].1),
                Landing::First(category) => {
                    let parent = category.as_deref().and_then(raw);
                    (
                        listed.partition_point(|(_, known, _)| key(*known) < key(parent)),
                        parent,
                    )
                }
                Landing::Last(category) => {
                    let parent = category.as_deref().and_then(raw);
                    (
                        listed.partition_point(|(_, known, _)| key(*known) <= key(parent)),
                        parent,
                    )
                }
            };
            let parent = parent.and_then(|id| {
                server
                    .categories
                    .get_key_value(id)
                    .map(|(id, _)| id.as_str())
            });
            listed.insert(to, (dragged, parent, position));
            let moved = (parent != was.filter(|id| server.categories.contains_key(*id)))
                .then_some((dragged, parent));
            numbered(&listed, moved);
        }
        let placements = placed
            .into_iter()
            .filter(|placement| {
                placement.id == dragged
                    || match kinds.get(placement.id.as_str()) {
                        Some((Kind::Category, _)) => true,
                        Some((_, parent)) => {
                            self.may(&manager(server, *parent), Permission::ManageChannels)
                        }
                        None => false,
                    }
            })
            .map(|placement| ChannelPlacement {
                room: discord::room_id(&server.id, &placement.id),
                position: placement.position,
                parent: placement
                    .parent
                    .map(|parent| parent.map(|id| discord::room_id(&server.id, &id))),
            })
            .collect();
        Some((discord::server_id(&server.id), placements))
    }
}

#[cfg(feature = "discord")]
type Kinds<'a> = HashMap<&'a str, (Kind, Option<&'a str>)>;

#[cfg(feature = "discord")]
fn kinds(server: &MarkedServer) -> Kinds<'_> {
    let mut kinds = HashMap::with_capacity(
        server.text_channels.len() + server.voice_channels.len() + server.categories.len(),
    );
    for (kind, channels) in [
        (Kind::Text, &server.text_channels),
        (Kind::Voice, &server.voice_channels),
    ] {
        for channel in channels {
            kinds.insert(channel.id.as_str(), (kind, channel.parent.as_deref()));
        }
    }
    for id in server.categories.keys() {
        kinds.insert(id.as_str(), (Kind::Category, None));
    }
    kinds
}

#[cfg(feature = "discord")]
fn raw(room: &str) -> Option<&str> {
    discord::parse_room(room).map(|(_, id)| id)
}

#[cfg(feature = "discord")]
fn order<'a>(server: &MarkedServer, parent: Option<&'a str>) -> (bool, i64, &'a str) {
    match parent.and_then(|id| Some((id, server.categories.get(id)?))) {
        Some((id, category)) => (true, category.position, id),
        None => (false, 0, ""),
    }
}

#[cfg(feature = "discord")]
fn list<'a>(
    channels: impl Iterator<Item = MarkedChannel<'a>>,
) -> Vec<(&'a str, Option<&'a str>, i64)> {
    channels
        .filter(|channel| channel.marks.access != selixyyap_discord::ready::Access::Hidden)
        .map(|MarkedChannel { channel, .. }| {
            (
                channel.id.as_str(),
                channel.parent.as_deref(),
                channel.position,
            )
        })
        .collect()
}

#[cfg(feature = "discord")]
fn manager(server: &MarkedServer, parent: Option<&str>) -> String {
    match parent.filter(|id| server.categories.contains_key(*id)) {
        Some(id) => discord::room_id(&server.id, id),
        None => discord::server_id(&server.id),
    }
}

#[cfg(feature = "discord")]
fn land<'a>(
    row: impl Fn(usize) -> Option<Row<'a>>,
    dragged: usize,
    onto: usize,
) -> Option<Landing> {
    use Kind::{Category, Text, Voice};
    if dragged == onto {
        return None;
    }
    let (moving, hovered) = (row(dragged)?, row(onto)?);
    let up = onto < dragged;
    let above = onto.checked_sub(1).and_then(&row);
    let below = row(onto + 1);
    let owned = |id: &str| id.to_owned();
    match (moving.kind, hovered.kind) {
        (Category, Category) if up => Some(Landing::Before(owned(hovered.id))),
        (Category, Category) => below
            .is_none_or(|next| next.kind == Category)
            .then(|| Landing::After(owned(hovered.id))),
        (Category, _) if up => None,
        (Category, _) => {
            let category = hovered.parent?;
            below
                .is_none_or(|next| next.parent != Some(category))
                .then(|| Landing::After(owned(category)))
                .filter(|_| category != moving.id)
        }
        (_, Category) if up => match above {
            None => Some(Landing::First(None)),
            Some(previous) if previous.kind == Category => {
                Some(Landing::Last(Some(owned(previous.id))))
            }
            Some(previous)
                if previous.kind == moving.kind
                    || moving.kind == Voice && previous.kind == Text =>
            {
                Some(Landing::Last(previous.parent.map(owned)))
            }
            Some(_) => None,
        },
        (_, Category) => match below {
            Some(next)
                if next.kind != Category
                    && next.parent == Some(hovered.id)
                    && next.kind != moving.kind
                    && !(moving.kind == Text && next.kind == Voice) =>
            {
                None
            }
            _ => Some(Landing::First(Some(owned(hovered.id)))),
        },
        (Text, Text) | (Voice, Voice) => Some(if up {
            Landing::Before(owned(hovered.id))
        } else {
            Landing::After(owned(hovered.id))
        }),
        (Text, Voice) if up => above
            .is_none_or(|previous| previous.kind != Voice)
            .then(|| Landing::Last(hovered.parent.map(owned))),
        (Voice, Text) if !up => below
            .is_none_or(|next| next.kind != Text)
            .then(|| Landing::First(hovered.parent.map(owned))),
        _ => None,
    }
}
