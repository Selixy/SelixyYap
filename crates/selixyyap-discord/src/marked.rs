use std::{ops::Deref, sync::Arc};

use crate::{
    notifications::Notifications,
    ready::{Access, Channel, Server},
};

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MarkedServer {
    #[serde(flatten)]
    pub server: Arc<Server>,
    #[serde(default)]
    pub marks: Arc<ServerMarks>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ServerMarks {
    pub muted: bool,
    pub roles: Vec<String>,
    pub notifications: Arc<Notifications>,
    pub suppress_everyone: bool,
    pub suppress_roles: bool,
    pub channels: Vec<ChannelMarks>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ChannelMarks {
    pub access: Access,
    pub mention_everyone: bool,
    pub muted: bool,
    pub unread: bool,
    pub mentions: u64,
    pub last_read: u64,
    pub quiet: bool,
    pub opened: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct MarkedChannel<'a> {
    pub channel: &'a Channel,
    pub marks: ChannelMarks,
}

impl ServerMarks {
    pub fn channel_mut(&mut self, server: &Server, id: &str) -> Option<&mut ChannelMarks> {
        let mut channels = server
            .text_channels
            .iter()
            .chain(&server.voice_channels)
            .chain(&server.threads);
        let at = channels.position(|channel| channel.id == id)?;
        let count = server.text_channels.len() + server.voice_channels.len() + server.threads.len();
        if self.channels.len() < count {
            self.channels.resize(count, ChannelMarks::default());
        }
        self.channels.get_mut(at)
    }
}

impl Deref for MarkedChannel<'_> {
    type Target = Channel;

    fn deref(&self) -> &Channel {
        self.channel
    }
}

impl Deref for MarkedServer {
    type Target = Server;

    fn deref(&self) -> &Server {
        &self.server
    }
}

impl From<Arc<Server>> for MarkedServer {
    fn from(server: Arc<Server>) -> Self {
        Self {
            server,
            marks: Arc::default(),
        }
    }
}

impl From<Server> for MarkedServer {
    fn from(server: Server) -> Self {
        Arc::new(server).into()
    }
}

impl MarkedServer {
    pub fn marked(
        server: Server,
        marks: ServerMarks,
        channel: impl FnMut(&Channel) -> ChannelMarks,
    ) -> Self {
        let channels = server
            .text_channels
            .iter()
            .chain(&server.voice_channels)
            .chain(&server.threads)
            .map(channel)
            .collect();
        Self {
            server: Arc::new(server),
            marks: Arc::new(ServerMarks { channels, ..marks }),
        }
    }

    fn at(&self, at: usize) -> ChannelMarks {
        self.marks.channels.get(at).copied().unwrap_or_default()
    }

    fn list<'a>(
        &'a self,
        channels: &'a [Channel],
        from: usize,
    ) -> impl DoubleEndedIterator<Item = MarkedChannel<'a>> + Clone + 'a {
        channels
            .iter()
            .enumerate()
            .map(move |(at, channel)| MarkedChannel {
                channel,
                marks: self.at(from + at),
            })
    }

    pub fn text_channels(&self) -> impl DoubleEndedIterator<Item = MarkedChannel<'_>> + Clone {
        self.list(&self.server.text_channels, 0)
    }

    pub fn voice_channels(&self) -> impl DoubleEndedIterator<Item = MarkedChannel<'_>> + Clone {
        self.list(&self.server.voice_channels, self.server.text_channels.len())
    }

    pub fn threads(&self) -> impl DoubleEndedIterator<Item = MarkedChannel<'_>> + Clone {
        self.list(
            &self.server.threads,
            self.server.text_channels.len() + self.server.voice_channels.len(),
        )
    }

    pub fn channels(&self) -> impl Iterator<Item = MarkedChannel<'_>> + Clone {
        self.text_channels()
            .chain(self.voice_channels())
            .chain(self.threads())
    }

    pub fn channel(&self, id: &str) -> Option<MarkedChannel<'_>> {
        self.channels().find(|channel| channel.id == id)
    }

    pub fn follows_only(&self) -> bool {
        self.server.community && self.marks.notifications.follows_only()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn each_channel_has_its_own_marks() {
        let channel = |id: &str| Channel {
            id: id.into(),
            ..Default::default()
        };
        let server = Server {
            text_channels: vec![channel("11"), channel("12")],
            voice_channels: vec![channel("21")],
            threads: vec![channel("31")],
            ..Default::default()
        };
        let marked = MarkedServer::marked(server, ServerMarks::default(), |channel| ChannelMarks {
            mentions: channel.id.parse().unwrap(),
            ..Default::default()
        });
        let mentions = |channels: Vec<MarkedChannel<'_>>| {
            channels
                .iter()
                .map(|channel| (channel.id.clone(), channel.marks.mentions.to_string()))
                .all(|(id, mentions)| id == mentions)
        };
        assert!(mentions(marked.text_channels().collect()));
        assert!(mentions(marked.voice_channels().collect()));
        assert!(mentions(marked.threads().collect()));
        assert_eq!(marked.channel("21").unwrap().marks.mentions, 21);
        assert_eq!(marked.channels().count(), 4);
    }

    #[test]
    fn a_cache_from_before_has_its_servers_unmarked() {
        let saved = json!({"id": "10", "name": "Server", "muted": true, "my_roles": ["20"],
            "text_channels": [{"id": "11", "name": "general", "position": 0, "parent": null,
                "overwrites": [], "access": "Locked", "mention_everyone": false,
                "unread": true, "mentions": 1, "muted": false}],
            "voice_channels": [], "categories": {}, "owner_id": null, "roles": {},
            "role_names": {}, "role_colors": {}, "role_positions": {},
            "mentionable_roles": [], "premium_tier": 0, "emojis": [], "joined_at": null,
            "banner": null, "icon": null, "member_count": null});
        let server: MarkedServer = serde_json::from_value(saved).unwrap();
        assert_eq!(server.name, "Server");
        assert_eq!(
            server.text_channels().next().unwrap().marks,
            ChannelMarks::default()
        );
        let marked = MarkedServer {
            marks: Arc::new(ServerMarks {
                muted: true,
                channels: vec![ChannelMarks {
                    unread: true,
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..server
        };
        let saved = serde_json::to_value(&marked).unwrap();
        assert_eq!(saved["name"], "Server");
        assert_eq!(
            serde_json::from_value::<MarkedServer>(saved).unwrap(),
            marked
        );
    }
}
