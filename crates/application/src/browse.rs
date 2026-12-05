use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct BrowseChannels {
    pub server: String,
    pub rows: Vec<BrowsedChannel>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct BrowsedChannel {
    pub id: String,
    pub name: String,
    pub topic: String,
    pub kind: BrowsedKind,
    pub followed: bool,
    pub by_category: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BrowsedKind {
    Category,
    #[default]
    Text,
    Announcement,
    Forum,
    Voice,
}

impl AppState {
    pub(super) fn offers_browse(&self, server: &str) -> bool {
        self.discord_online
            && self
                .servers
                .iter()
                .any(|known| known.id == server && known.community)
    }
}

impl Application {
    pub(super) fn open_browse(&mut self) -> Vec<Effect> {
        let Navigation::Server(server) = self.state.navigation.clone() else {
            return vec![];
        };
        if self.state.browse.is_some() || !self.state.offers_browse(&server) {
            return vec![];
        }
        let previous = self.state.place();
        let effects = self.deselect();
        self.state.browse = self
            .browse_rows(&server)
            .map(|rows| BrowseChannels { server, rows });
        if let Some(browse) = &self.state.browse
            && !self.state.nav_walking
        {
            self.state
                .record_visit(previous, &HistoryPlace::Browse(browse.server.clone()));
        }
        effects
    }

    #[cfg(feature = "discord")]
    pub(super) fn refresh_browse(&mut self) {
        let Some(server) = self
            .state
            .browse
            .as_ref()
            .map(|browse| browse.server.clone())
        else {
            return;
        };
        let rows = self
            .state
            .offers_browse(&server)
            .then(|| self.browse_rows(&server))
            .flatten();
        match rows {
            Some(rows) => {
                if let Some(browse) = self.state.browse.as_mut()
                    && browse.rows != rows
                {
                    browse.rows = rows;
                }
            }
            None => self.state.browse = None,
        }
    }

    fn browse_rows(&self, server: &str) -> Option<Vec<BrowsedChannel>> {
        #[cfg(feature = "discord")]
        {
            use selixyyap_discord::ready::Access;
            let (known, None, _) = self.discord_place(server)? else {
                return None;
            };
            let settings = &known.marks.notifications;
            let names = self.discord.as_ref()?.names.read();
            let all = !settings.follows_only() && !settings.follows_any();
            let mut channels: Vec<_> = known
                .text_channels()
                .map(|channel| (false, channel))
                .chain(known.voice_channels().map(|channel| (true, channel)))
                .filter(|(_, channel)| channel.marks.access != Access::Hidden)
                .map(|(voice, channel)| (voice, channel.channel))
                .collect();
            channels.sort_by_cached_key(|(voice, channel)| {
                (
                    known.category_order(channel),
                    *voice,
                    channel.position,
                    channel.id.clone(),
                )
            });
            let mut rows = Vec::with_capacity(channels.len());
            let mut heading: Option<&str> = None;
            for (voice, channel) in channels {
                let category = channel
                    .parent
                    .as_deref()
                    .filter(|parent| known.categories.contains_key(*parent));
                let by_category = category.is_some_and(|category| settings.of(category).followed());
                if let Some(category) = category
                    && heading != Some(category)
                {
                    heading = Some(category);
                    rows.push(BrowsedChannel {
                        id: discord::room_id(&known.id, category),
                        name: known.categories[category].name.clone(),
                        topic: String::new(),
                        kind: BrowsedKind::Category,
                        followed: all || by_category,
                        by_category: false,
                    });
                }
                rows.push(BrowsedChannel {
                    id: discord::room_id(&known.id, &channel.id),
                    name: channel.name.clone(),
                    topic: channel
                        .topic
                        .as_deref()
                        .map(|topic| chat::plain_snippet(&names.render(Some(known), topic)))
                        .unwrap_or_default(),
                    kind: if voice {
                        BrowsedKind::Voice
                    } else if channel.forum.is_some() {
                        BrowsedKind::Forum
                    } else if channel.announcement {
                        BrowsedKind::Announcement
                    } else {
                        BrowsedKind::Text
                    },
                    followed: all || by_category || settings.of(&channel.id).followed(),
                    by_category,
                });
            }
            Some(rows)
        }
        #[cfg(not(feature = "discord"))]
        {
            let _ = server;
            None
        }
    }

    pub(super) fn browse_follow(&self, room: String, follow: bool) -> Vec<Effect> {
        let Some(row) = self
            .state
            .browse
            .as_ref()
            .and_then(|browse| browse.rows.iter().find(|row| row.id == room))
        else {
            return vec![];
        };
        if row.followed == follow || row.by_category || !self.state.discord_online {
            return vec![];
        }
        #[cfg(feature = "discord")]
        if let Some((known, Some(channel), _)) = self.discord_place(&room) {
            use selixyyap_discord::ready::Access;
            let settings = &known.marks.notifications;
            if settings.follows_only() {
                let flags = settings.of(channel).follow_flags(follow);
                return vec![Effect::Backend(Command::Discord(
                    DiscordCommand::FollowChannel { room, flags },
                ))];
            }
            let follow: Vec<(String, u64)> = if settings.follows_any() {
                vec![(
                    channel.to_owned(),
                    settings.of(channel).follow_flags(follow),
                )]
            } else {
                known
                    .text_channels()
                    .chain(known.voice_channels())
                    .filter(|known| known.marks.access != Access::Hidden && known.id != channel)
                    .map(|known| known.channel.id.as_str())
                    .chain(follow.then_some(channel))
                    .map(|id| (id.to_owned(), settings.of(id).follow_flags(true)))
                    .collect()
            };
            return vec![Effect::Backend(Command::Discord(
                DiscordCommand::ShowAllChannels {
                    server: discord::server_id(&known.id),
                    flags: settings.show_all_flags(false),
                    follow,
                },
            ))];
        }
        vec![]
    }
}
