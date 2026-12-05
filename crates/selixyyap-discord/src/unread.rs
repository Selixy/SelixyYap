use std::{collections::HashMap, sync::Arc};

use serde_json::Value;

use crate::{
    event::Event,
    message::{iso_ms, snowflake_at},
    notifications::{Level, Notifications},
    ready::{Access, Channel, PRIVATE, Thread},
};

#[derive(Clone, Copy, Default)]
struct Read {
    last: u64,
    mentions: u64,
}

#[derive(Default)]
pub struct Unreads {
    last_messages: HashMap<String, u64>,
    reads: HashMap<String, Read>,
    joined: HashMap<String, u64>,
    settings: HashMap<String, Arc<Notifications>>,
    default_levels: HashMap<String, Level>,
}

fn entries(value: &Value) -> impl Iterator<Item = &Value> {
    value
        .as_array()
        .or_else(|| value["entries"].as_array())
        .into_iter()
        .flatten()
}

fn snowflake(value: &Value) -> Option<u64> {
    value.as_str()?.parse().ok()
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

impl Unreads {
    pub fn from_ready(ready: &Value) -> Self {
        let mut unreads = Self::default();
        for guild in ready["guilds"].as_array().into_iter().flatten() {
            unreads.learn_server(guild);
        }
        for channel in ready["private_channels"].as_array().into_iter().flatten() {
            unreads.learn_channel(channel);
        }
        for read in entries(&ready["read_state"]) {
            if read["read_state_type"].as_u64().unwrap_or(0) != 0 {
                continue;
            }
            if let Some(channel) = read["id"].as_str() {
                unreads.reads.insert(
                    channel.to_owned(),
                    Read {
                        last: snowflake(&read["last_message_id"]).unwrap_or_default(),
                        mentions: read["mention_count"].as_u64().unwrap_or_default(),
                    },
                );
            }
        }
        for settings in entries(&ready["user_guild_settings"]) {
            unreads.learn_settings(settings);
        }
        unreads
    }

    pub fn learn_channel(&mut self, channel: &Value) {
        if let (Some(id), Some(last)) = (
            channel["id"].as_str(),
            snowflake(&channel["last_message_id"]),
        ) {
            self.newer(id, last);
        }
    }

    pub fn learn_thread(&mut self, thread: &Value) {
        self.learn_channel(thread);
        if let Some(id) = thread["id"].as_str() {
            self.joined_thread(id, &thread["member"]);
        }
    }

    pub fn joined_thread(&mut self, thread: &str, member: &Value) {
        if let Some(joined) = member["join_timestamp"].as_str().and_then(iso_ms) {
            self.reads.entry(thread.to_owned()).or_insert(Read {
                last: snowflake_at(joined),
                mentions: 0,
            });
        }
    }

    fn learn_server(&mut self, guild: &Value) {
        for channel in guild["channels"].as_array().into_iter().flatten() {
            self.learn_channel(channel);
        }
        for thread in guild["threads"].as_array().into_iter().flatten() {
            self.learn_thread(thread);
        }
        let level = Level::from(&guild["properties"]["default_message_notifications"])
            .or_else(|| Level::from(&guild["default_message_notifications"]));
        if let (Some(id), Some(level)) = (guild["id"].as_str(), level) {
            self.default_levels.insert(id.to_owned(), level);
        }
    }

    pub fn learn_own_member(&mut self, guild: &str, member: &Value) {
        if let Some(joined) = member["joined_at"].as_str().and_then(iso_ms) {
            self.joined.insert(guild.to_owned(), snowflake_at(joined));
        }
    }

    fn learn_settings(&mut self, value: &Value) {
        let guild = value["guild_id"].as_str().unwrap_or(PRIVATE);
        let settings = Notifications::read(value);
        if self
            .settings
            .get(guild)
            .is_none_or(|known| **known != settings)
        {
            self.settings.insert(guild.to_owned(), Arc::new(settings));
        }
    }

    pub fn settings(&self, guild: &str) -> Option<&Arc<Notifications>> {
        self.settings.get(guild)
    }

    pub fn next_mute_end(&self) -> Option<u64> {
        let now = now();
        self.settings
            .values()
            .filter_map(|settings| settings.next_end(now))
            .min()
    }

    fn newer(&mut self, channel: &str, message: u64) {
        let last = self.last_messages.entry(channel.to_owned()).or_default();
        *last = (*last).max(message);
    }

    pub fn apply(
        &mut self,
        event: &Event,
        data: &Value,
        me: &str,
        roles: &HashMap<String, Vec<String>>,
    ) -> bool {
        match event {
            Event::MessageCreate
                if data["flags"].as_u64().unwrap_or_default() & crate::message::EPHEMERAL != 0 =>
            {
                false
            }
            Event::MessageCreate => {
                let (Some(channel), Some(id)) =
                    (data["channel_id"].as_str(), snowflake(&data["id"]))
                else {
                    return false;
                };
                let guild = data["guild_id"].as_str().unwrap_or(PRIVATE);
                let before = self.state(guild, channel);
                self.newer(channel, id);
                if data["author"]["id"] == me {
                    self.reads.insert(
                        channel.to_owned(),
                        Read {
                            last: id,
                            mentions: 0,
                        },
                    );
                } else if guild == PRIVATE || self.mentions_me(guild, data, me, roles.get(guild)) {
                    self.read(guild, channel).mentions += 1;
                }
                before != self.state(guild, channel)
            }
            Event::MessageAck => {
                let (Some(channel), Some(id)) =
                    (data["channel_id"].as_str(), snowflake(&data["message_id"]))
                else {
                    return false;
                };
                self.reads.insert(
                    channel.to_owned(),
                    Read {
                        last: id,
                        mentions: data["mention_count"].as_u64().unwrap_or_default(),
                    },
                );
                true
            }
            Event::ChannelCreate | Event::ChannelUpdate => {
                self.learn_channel(data);
                true
            }
            Event::ThreadCreate | Event::ThreadUpdate => {
                self.learn_thread(data);
                if data["newly_created"] == true
                    && let (Some(parent), Some(id)) =
                        (data["parent_id"].as_str(), snowflake(&data["id"]))
                {
                    self.newer(parent, id);
                }
                true
            }
            Event::ThreadListSync => {
                for thread in data["threads"].as_array().into_iter().flatten() {
                    self.learn_channel(thread);
                }
                for member in data["members"].as_array().into_iter().flatten() {
                    if let Some(thread) = member["id"].as_str() {
                        self.joined_thread(thread, member);
                    }
                }
                true
            }
            Event::ThreadMemberUpdate => {
                if let Some(thread) = data["id"].as_str() {
                    self.joined_thread(thread, data);
                }
                true
            }
            Event::GuildCreate => {
                self.learn_server(data);
                true
            }
            Event::UserGuildSettingsUpdate => {
                self.learn_settings(data);
                true
            }
            Event::PassiveUpdateV1 | Event::PassiveUpdateV2 => {
                let channels = data["channels"]
                    .as_array()
                    .or_else(|| data["updated_channels"].as_array());
                for channel in channels.into_iter().flatten() {
                    self.learn_channel(channel);
                }
                true
            }
            _ => false,
        }
    }

    pub fn notifies(
        &self,
        message: &Value,
        me: &str,
        roles: &HashMap<String, Vec<String>>,
        place: &str,
        category: Option<&str>,
        thread: Option<&Thread>,
    ) -> bool {
        let kind = message["type"].as_u64().unwrap_or_default();
        if message["author"]["id"] == me || !crate::message::written(kind) {
            return false;
        }
        let Some(channel) = message["channel_id"].as_str() else {
            return false;
        };
        let now = now();
        let Some(guild) = message["guild_id"].as_str() else {
            return !self
                .settings
                .get(PRIVATE)
                .is_some_and(|settings| settings.channel_muted(channel, now));
        };
        if thread.is_some_and(|thread| !thread.joined) {
            return self.mentions_me(guild, message, me, roles.get(guild));
        }
        let settings = self.settings.get(guild);
        let default = self.default_levels.get(guild).copied().unwrap_or_default();
        let level = thread.and_then(|thread| thread.level).unwrap_or_else(|| {
            settings.map_or(default, |settings| settings.level(place, category, default))
        });
        let muted = thread.is_some_and(|thread| thread.mute.active(now))
            || settings.is_some_and(|settings| {
                settings.mute.active(now)
                    || [Some(place), category]
                        .into_iter()
                        .flatten()
                        .any(|place| settings.channel_muted(place, now))
            });
        match level {
            Level::Nothing => false,
            Level::All if !muted => true,
            _ => self.mentions_me(guild, message, me, roles.get(guild)),
        }
    }

    fn mentions_me(
        &self,
        guild: &str,
        message: &Value,
        me: &str,
        roles: Option<&Vec<String>>,
    ) -> bool {
        let settings = self.settings.get(guild);
        let mentions = message["mentions"].as_array().into_iter().flatten();
        let user = mentions.clone().any(|user| user["id"] == me);
        let everyone = message["mention_everyone"].as_bool().unwrap_or(false)
            && !settings.is_some_and(|settings| settings.suppress_everyone);
        let role = !settings.is_some_and(|settings| settings.suppress_roles)
            && message["mention_roles"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(|role| roles.is_some_and(|roles| roles.iter().any(|mine| mine == role)));
        user || everyone || role
    }

    fn read(&mut self, guild: &str, channel: &str) -> &mut Read {
        let joined = self.joined.get(guild).copied().unwrap_or_default();
        self.reads.entry(channel.to_owned()).or_insert(Read {
            last: joined,
            mentions: 0,
        })
    }

    fn state(&self, guild: &str, channel: &str) -> (bool, u64) {
        let last = self.last_messages.get(channel).copied().unwrap_or_default();
        let read = self.read_state(guild, channel);
        (last > read.last, read.mentions)
    }

    fn read_state(&self, guild: &str, channel: &str) -> Read {
        self.reads.get(channel).copied().unwrap_or(Read {
            last: if guild == PRIVATE {
                self.last_message(channel)
            } else {
                self.joined.get(guild).copied().unwrap_or_default()
            },
            mentions: 0,
        })
    }

    pub fn last_read(&self, guild: &str, channel: &str) -> u64 {
        self.read_state(guild, channel).last
    }

    pub fn opened(&self, channel: &str) -> bool {
        self.reads.contains_key(channel)
    }

    pub fn last_message(&self, channel: &str) -> u64 {
        self.last_messages.get(channel).copied().unwrap_or_default()
    }

    pub fn mark_read(&mut self, guild: &str, channel: &str) -> Option<String> {
        let (unread, mentions) = self.state(guild, channel);
        if !unread && mentions == 0 {
            return None;
        }
        let last = self.last_messages.get(channel).copied()?;
        self.reads
            .insert(channel.to_owned(), Read { last, mentions: 0 });
        Some(last.to_string())
    }

    pub fn mark_unread(&mut self, channel: &str, last: u64, mentions: u64) {
        self.reads
            .insert(channel.to_owned(), Read { last, mentions });
    }

    pub fn suppressed(&self, guild: &str) -> (bool, bool) {
        self.settings.get(guild).map_or((false, false), |settings| {
            (settings.suppress_everyone, settings.suppress_roles)
        })
    }

    pub fn server_muted(&self, guild: &str) -> bool {
        self.settings
            .get(guild)
            .is_some_and(|settings| settings.mute.active(now()))
    }

    pub fn channel(&self, guild: &str, channel: &Channel, access: Access) -> (bool, bool, u64) {
        let settings = self.settings.get(guild);
        let now = now();
        let channel_muted =
            |id: &str| settings.is_some_and(|settings| settings.channel_muted(id, now));
        let muted = channel_muted(&channel.id)
            || channel.parent.as_deref().is_some_and(channel_muted)
            || channel
                .thread
                .as_ref()
                .is_some_and(|thread| thread.mute.active(now));
        let (unread, mentions) = self.state(guild, &channel.id);
        let readable = access != Access::Hidden;
        (
            muted,
            readable && unread && !muted,
            if readable { mentions } else { 0 },
        )
    }

    pub fn private_marks(&self, id: &str) -> (bool, bool, u64, u64) {
        let muted = self
            .settings
            .get(PRIVATE)
            .is_some_and(|settings| settings.channel_muted(id, now()));
        let (unread, mentions) = self.state(PRIVATE, id);
        (
            muted,
            unread && !muted,
            if muted { 0 } else { mentions },
            self.last_read(PRIVATE, id),
        )
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::ready;

    #[test]
    fn notifies_by_level_mute_and_mention() {
        let ready = json!({
            "guilds": [
                {"id": "10", "properties": {"name": "All", "default_message_notifications": 0}},
                {"id": "20", "properties": {"name": "Big", "default_message_notifications": 1}},
            ],
            "user_guild_settings": {"entries": [
                {"guild_id": "10", "muted": false, "message_notifications": 3, "channel_overrides": [
                    {"channel_id": "12", "muted": false, "message_notifications": 2},
                    {"channel_id": "4", "muted": true, "message_notifications": 3},
                ]},
                {"guild_id": null, "channel_overrides": [{"channel_id": "50", "muted": true}]},
            ]},
        });
        let unreads = Unreads::from_ready(&ready);
        let roles = HashMap::new();
        let message = |guild: Option<&str>, channel: &str, extra: Value| {
            let mut message = json!({"id": "600", "channel_id": channel, "author": {"id": "2"}});
            if let Some(guild) = guild {
                message["guild_id"] = guild.into();
            }
            message
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            message
        };
        let notifies = |message: &Value, category: Option<&str>| {
            let place = message["channel_id"].as_str().unwrap();
            unreads.notifies(message, "1", &roles, place, category, None)
        };
        let ping = json!({"mentions": [{"id": "1"}]});
        assert!(notifies(&message(Some("10"), "11", json!({})), None));
        assert!(!notifies(&message(Some("10"), "12", ping.clone()), None));
        assert!(!notifies(&message(Some("10"), "13", json!({})), Some("4")));
        assert!(notifies(
            &message(Some("10"), "13", ping.clone()),
            Some("4")
        ));
        assert!(!notifies(&message(Some("20"), "21", json!({})), None));
        assert!(notifies(&message(Some("20"), "21", ping), None));
        assert!(notifies(&message(None, "40", json!({})), None));
        assert!(!notifies(&message(None, "50", json!({})), None));
        assert!(!notifies(
            &message(None, "40", json!({"author": {"id": "1"}})),
            None
        ));
        assert!(!notifies(
            &message(Some("10"), "11", json!({"type": 7})),
            None
        ));
        for kind in [20, 23] {
            let answer = json!({"type": kind, "author": {"id": "3", "bot": true},
                "mentions": [{"id": "1"}]});
            assert!(notifies(&message(Some("20"), "21", answer), None));
            let quiet = json!({"type": kind, "author": {"id": "3", "bot": true}});
            assert!(!notifies(&message(Some("20"), "21", quiet), None));
        }
    }

    #[test]
    fn tracks_unreads_mentions_and_mutes() {
        let ready = json!({
            "guilds": [{"id": "10", "properties": {"name": "Test"}, "channels": [
                {"id": "4", "type": 4, "position": 0},
                {"id": "11", "type": 0, "last_message_id": "500"},
                {"id": "12", "type": 0, "last_message_id": "500"},
                {"id": "13", "type": 0, "last_message_id": "50"},
                {"id": "14", "type": 0, "last_message_id": "900", "parent_id": "4"},
            ]}],
            "read_state": {"entries": [
                {"id": "11", "last_message_id": "500", "mention_count": 0},
                {"id": "12", "last_message_id": "400", "mention_count": 0},
            ], "partial": false, "version": 1},
            "user_guild_settings": {"entries": [
                {"guild_id": "10", "muted": false, "suppress_everyone": true,
                 "channel_overrides": [{"channel_id": "4", "muted": true, "mute_config": null}]},
            ]},
        });
        let mut unreads = Unreads::from_ready(&ready);
        unreads.learn_own_member("10", &json!({"joined_at": "2015-01-01T00:00:00+00:00"}));
        let mut server = ready::servers(&ready).remove(0);
        let state = |unreads: &Unreads, server: &mut ready::Server| {
            server
                .text_channels
                .iter()
                .map(|channel| {
                    let (_, unread, mentions) =
                        unreads.channel(&server.id, channel, ready::Access::Join);
                    (unread, mentions)
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            state(&unreads, &mut server),
            [(false, 0), (true, 0), (true, 0), (false, 0)]
        );

        let roles = HashMap::from([("10".to_owned(), vec!["30".to_owned()])]);
        let message = |id: &str, extra: Value| {
            let mut message =
                json!({"id": id, "channel_id": "11", "guild_id": "10", "author": {"id": "2"}});
            message
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            message
        };
        assert!(unreads.apply(
            &Event::MessageCreate,
            &message("600", json!({})),
            "1",
            &roles
        ));
        assert!(unreads.apply(
            &Event::MessageCreate,
            &message("601", json!({"mentions": [{"id": "1"}]})),
            "1",
            &roles
        ));
        unreads.apply(
            &Event::MessageCreate,
            &message("602", json!({"mention_roles": ["30"]})),
            "1",
            &roles,
        );
        unreads.apply(
            &Event::MessageCreate,
            &message("603", json!({"mention_everyone": true})),
            "1",
            &roles,
        );
        assert_eq!(
            state(&unreads, &mut server)[0],
            (true, 2),
            "@everyone is suppressed"
        );
        assert!(
            !unreads.apply(
                &Event::MessageCreate,
                &message("604", json!({})),
                "1",
                &roles
            ),
            "already unread"
        );

        let read = |unreads: &Unreads, server: &ready::Server| {
            server
                .text_channels
                .iter()
                .map(|channel| unreads.last_read(&server.id, &channel.id))
                .collect::<Vec<_>>()
        };
        let joined = snowflake_at(iso_ms("2015-01-01T00:00:00+00:00").unwrap());
        assert_eq!(read(&unreads, &server), [500, 400, joined, joined]);

        assert_eq!(unreads.mark_read("10", "11").as_deref(), Some("604"));
        assert_eq!(unreads.mark_read("10", "11"), None);
        assert_eq!(state(&unreads, &mut server)[0], (false, 0));
        assert_eq!(read(&unreads, &server)[0], 604);
        unreads.mark_unread("11", 601, 1);
        assert_eq!(state(&unreads, &mut server)[0], (true, 1));
        assert_eq!(read(&unreads, &server)[0], 601);
        unreads.mark_read("10", "11");

        unreads.apply(
            &Event::MessageAck,
            &json!({"channel_id": "12", "message_id": "500"}),
            "1",
            &roles,
        );
        unreads.apply(
            &Event::MessageCreate,
            &json!({"id": "700", "channel_id": "13", "guild_id": "10", "author": {"id": "1"}}),
            "1",
            &roles,
        );
        assert_eq!(state(&unreads, &mut server)[1..3], [(false, 0), (false, 0)]);
    }
}
