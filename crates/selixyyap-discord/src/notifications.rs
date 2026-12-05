use std::collections::HashMap;

use serde_json::{Map, Value, json};

use crate::message::iso_ms;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Level {
    All,
    #[default]
    Mentions,
    Nothing,
}

impl Level {
    pub fn from(value: &Value) -> Option<Self> {
        match value.as_u64()? {
            0 => Some(Self::All),
            1 => Some(Self::Mentions),
            2 => Some(Self::Nothing),
            _ => None,
        }
    }

    pub fn code(level: Option<Self>) -> u64 {
        match level {
            Some(Self::All) => 0,
            Some(Self::Mentions) => 1,
            Some(Self::Nothing) => 2,
            None => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Mute {
    pub muted: bool,
    pub until: Option<u64>,
}

impl Mute {
    pub(crate) fn read(value: &Value) -> Self {
        let muted = value["muted"].as_bool().unwrap_or(false);
        Self {
            muted,
            until: value["mute_config"]["end_time"]
                .as_str()
                .and_then(iso_ms)
                .filter(|_| muted),
        }
    }

    pub fn active(&self, now: u64) -> bool {
        self.muted && self.until.is_none_or(|until| until > now)
    }
}

pub const PINNED: u64 = 1 << 11;
const OPT_IN_ENABLED: u64 = 1 << 12;
const OPT_IN_CHANNELS_ON: u64 = 1 << 14;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Override {
    pub mute: Mute,
    pub level: Option<Level>,
    #[serde(default)]
    pub flags: u64,
}

impl Override {
    pub fn pinned(&self) -> bool {
        self.flags & PINNED != 0
    }

    pub fn pin_flags(&self, pin: bool) -> u64 {
        if pin {
            self.flags | PINNED | OPT_IN_ENABLED
        } else {
            self.flags & !PINNED
        }
    }

    pub fn followed(&self) -> bool {
        self.flags & OPT_IN_ENABLED != 0
    }

    pub fn follow_flags(&self, follow: bool) -> u64 {
        if follow {
            self.flags | OPT_IN_ENABLED
        } else {
            self.flags & !(OPT_IN_ENABLED | PINNED)
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Notifications {
    pub mute: Mute,
    pub level: Option<Level>,
    pub suppress_everyone: bool,
    pub suppress_roles: bool,
    pub hide_muted_channels: bool,
    pub overrides: HashMap<String, Override>,
    #[serde(default)]
    pub flags: u64,
}

impl Notifications {
    pub fn read(value: &Value) -> Self {
        let overrides = value["channel_overrides"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|channel| {
                Some((
                    channel["channel_id"].as_str()?.to_owned(),
                    Override {
                        mute: Mute::read(channel),
                        level: Level::from(&channel["message_notifications"]),
                        flags: channel["flags"].as_u64().unwrap_or_default(),
                    },
                ))
            })
            .collect();
        Self {
            mute: Mute::read(value),
            level: Level::from(&value["message_notifications"]),
            suppress_everyone: value["suppress_everyone"].as_bool().unwrap_or(false),
            suppress_roles: value["suppress_roles"].as_bool().unwrap_or(false),
            hide_muted_channels: value["hide_muted_channels"].as_bool().unwrap_or(false),
            overrides,
            flags: value["flags"].as_u64().unwrap_or_default(),
        }
    }

    pub fn of(&self, channel: &str) -> Override {
        self.overrides.get(channel).copied().unwrap_or_default()
    }

    pub fn channel_muted(&self, channel: &str, now: u64) -> bool {
        self.overrides
            .get(channel)
            .is_some_and(|channel| channel.mute.active(now))
    }

    pub fn level(&self, channel: &str, category: Option<&str>, default: Level) -> Level {
        [Some(channel), category]
            .into_iter()
            .flatten()
            .find_map(|place| self.overrides.get(place)?.level)
            .or(self.level)
            .unwrap_or(default)
    }

    pub fn follows_only(&self) -> bool {
        self.flags & OPT_IN_CHANNELS_ON != 0
    }

    pub fn follows(&self, channel: &str, category: Option<&str>) -> bool {
        [Some(channel), category]
            .into_iter()
            .flatten()
            .any(|place| self.of(place).followed())
    }

    pub fn follows_any(&self) -> bool {
        self.overrides.values().any(Override::followed)
    }

    pub fn show_all_flags(&self, show: bool) -> u64 {
        if show {
            self.flags & !OPT_IN_CHANNELS_ON
        } else {
            self.flags | OPT_IN_CHANNELS_ON
        }
    }

    pub fn pinned(&self) -> impl Iterator<Item = &str> {
        self.overrides
            .iter()
            .filter(|(_, channel)| channel.pinned())
            .map(|(id, _)| id.as_str())
    }

    pub fn next_end(&self, now: u64) -> Option<u64> {
        std::iter::once(&self.mute)
            .chain(self.overrides.values().map(|channel| &channel.mute))
            .filter(|mute| mute.active(now))
            .filter_map(|mute| mute.until)
            .min()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Mute {
        muted: bool,
        seconds: Option<u64>,
    },
    Level(Option<Level>),
    HideMutedChannels(bool),
    SuppressEveryone(bool),
    SuppressRoles(bool),
}

impl Change {
    pub fn body(self, channel: Option<&str>) -> Option<Value> {
        let mut fields = Map::new();
        match self {
            Self::Mute { muted, seconds } => {
                let config = muted.then(|| match seconds {
                    Some(seconds) => {
                        let end = chrono::Utc::now()
                            + chrono::Duration::seconds(i64::try_from(seconds).unwrap_or(i64::MAX));
                        json!({
                            "selected_time_window": seconds,
                            "end_time": end.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                        })
                    }
                    None => json!({"selected_time_window": -1, "end_time": null}),
                });
                fields.insert("muted".into(), muted.into());
                fields.insert("mute_config".into(), config.into());
            }
            Self::Level(level) => {
                fields.insert("message_notifications".into(), Level::code(level).into());
            }
            Self::HideMutedChannels(_) | Self::SuppressEveryone(_) | Self::SuppressRoles(_)
                if channel.is_some() =>
            {
                return None;
            }
            Self::HideMutedChannels(on) => {
                fields.insert("hide_muted_channels".into(), on.into());
            }
            Self::SuppressEveryone(on) => {
                fields.insert("suppress_everyone".into(), on.into());
            }
            Self::SuppressRoles(on) => {
                fields.insert("suppress_roles".into(), on.into());
            }
        }
        Some(match channel {
            Some(channel) => json!({"channel_overrides": {channel: fields}}),
            None => Value::Object(fields),
        })
    }
}

pub fn show_all_body(flags: u64, follow: &[(String, u64)]) -> Value {
    let mut body = json!({"flags": flags});
    if !follow.is_empty() {
        body["channel_overrides"] = follow
            .iter()
            .map(|(channel, flags)| (channel.clone(), json!({"flags": flags})))
            .collect::<Map<_, _>>()
            .into();
    }
    body
}

pub fn flags_body(guild: &str, channel: &str, flags: u64) -> Value {
    json!({"guilds": {guild: {"channel_overrides": {channel: {"flags": flags}}}}})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_mutes_levels_and_overrides() {
        let settings = Notifications::read(&json!({
            "guild_id": "10", "muted": true,
            "mute_config": {"end_time": "2030-01-01T00:00:00.000Z", "selected_time_window": 900},
            "message_notifications": 3, "suppress_everyone": true, "hide_muted_channels": true,
            "channel_overrides": [
                {"channel_id": "4", "muted": true, "mute_config": null, "message_notifications": 0},
                {"channel_id": "11", "muted": false, "message_notifications": 3},
                {"channel_id": "12", "muted": true,
                 "mute_config": {"end_time": "2020-01-01T00:00:00+00:00"}, "message_notifications": 2},
            ],
        }));
        let now = iso_ms("2026-10-13T00:00:00Z").unwrap();
        let end = iso_ms("2030-01-01T00:00:00Z").unwrap();
        assert_eq!(
            settings.mute,
            Mute {
                muted: true,
                until: Some(end)
            }
        );
        assert!(settings.mute.active(now));
        assert!(!settings.mute.active(end));
        assert_eq!(settings.level, None);
        assert!(settings.suppress_everyone && !settings.suppress_roles);
        assert!(settings.hide_muted_channels);
        assert!(settings.channel_muted("4", now));
        assert!(!settings.channel_muted("11", now));
        assert!(!settings.channel_muted("12", now));
        assert_eq!(
            settings.level("12", Some("4"), Level::Mentions),
            Level::Nothing
        );
        assert_eq!(settings.level("11", Some("4"), Level::Mentions), Level::All);
        assert_eq!(settings.level("11", None, Level::Mentions), Level::Mentions);
        assert_eq!(settings.next_end(now), Some(end));
        assert_eq!(settings.of("11").level, None);
    }

    #[test]
    fn pins_and_unpins_as_discords_client_does() {
        let settings = Notifications::read(&json!({
            "guild_id": "10",
            "channel_overrides": [
                {"channel_id": "4", "muted": false, "message_notifications": 3, "flags": 6144},
                {"channel_id": "11", "muted": true, "message_notifications": 3, "flags": 1024},
            ],
        }));
        assert_eq!(settings.pinned().collect::<Vec<_>>(), ["4"]);
        assert_eq!(settings.of("12").pin_flags(true), 6144);
        assert_eq!(settings.of("11").pin_flags(true), 1024 | 6144);
        assert_eq!(settings.of("4").pin_flags(false), 4096);
        assert_eq!(
            flags_body("10", "12", 6144),
            json!({"guilds": {"10": {"channel_overrides": {"12": {"flags": 6144}}}}})
        );
    }

    #[test]
    fn follows_channels_as_discords_client_does() {
        let settings = Notifications::read(&json!({
            "guild_id": "10",
            "flags": 16384 | 1,
            "channel_overrides": [
                {"channel_id": "4", "muted": false, "message_notifications": 3, "flags": 4096},
                {"channel_id": "11", "muted": false, "message_notifications": 3, "flags": 6144},
                {"channel_id": "12", "muted": true, "message_notifications": 3, "flags": 1024},
            ],
        }));
        assert!(settings.follows_only());
        assert!(settings.follows("11", None));
        assert!(settings.follows("13", Some("4")), "through its category");
        assert!(!settings.follows("12", None));
        assert!(settings.follows_any());
        assert_eq!(settings.of("12").follow_flags(true), 1024 | 4096);
        assert_eq!(settings.of("11").follow_flags(false), 0);
        assert_eq!(settings.show_all_flags(true), 1);
        assert_eq!(settings.show_all_flags(false), 16384 | 1);
        assert!(!Notifications::default().follows_only());
        assert_eq!(show_all_body(0, &[]), json!({"flags": 0}));
        assert_eq!(
            show_all_body(16384, &[("11".into(), 4096), ("12".into(), 5120)]),
            json!({"flags": 16384, "channel_overrides": {
                "11": {"flags": 4096}, "12": {"flags": 5120},
            }})
        );
    }

    #[test]
    fn writes_changes_as_discord_takes_them() {
        assert_eq!(
            Change::Level(Some(Level::Nothing)).body(None),
            Some(json!({"message_notifications": 2}))
        );
        assert_eq!(
            Change::Level(None).body(Some("11")),
            Some(json!({"channel_overrides": {"11": {"message_notifications": 3}}}))
        );
        assert_eq!(
            Change::Mute {
                muted: false,
                seconds: None
            }
            .body(Some("11")),
            Some(json!({"channel_overrides": {"11": {"muted": false, "mute_config": null}}}))
        );
        assert_eq!(
            Change::Mute {
                muted: true,
                seconds: None
            }
            .body(None),
            Some(
                json!({"muted": true, "mute_config": {"selected_time_window": -1, "end_time": null}})
            )
        );
        let timed = Change::Mute {
            muted: true,
            seconds: Some(900),
        }
        .body(None)
        .unwrap();
        assert_eq!(timed["mute_config"]["selected_time_window"], 900);
        assert!(timed["mute_config"]["end_time"].as_str().is_some());
        assert_eq!(
            Change::HideMutedChannels(true).body(None),
            Some(json!({"hide_muted_channels": true}))
        );
        assert_eq!(Change::SuppressRoles(true).body(Some("11")), None);
    }
}
