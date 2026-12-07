use serde_json::Value;

use crate::ready;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerProfile {
    pub name: String,
    pub description: String,
    pub icon: Option<String>,
}

pub fn parse_profile(guild: &str, profile: &Value) -> ServerProfile {
    ServerProfile {
        name: profile["name"].as_str().unwrap_or_default().to_owned(),
        description: profile["description"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        icon: profile["icon_hash"]
            .as_str()
            .map(|hash| ready::server_icon(guild, hash)),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuildSettings {
    pub system_channel: Option<String>,
    pub system_flags: u64,
    pub default_notifications: u8,
    pub afk_channel: Option<String>,
    pub afk_timeout: u32,
    pub banner: Option<String>,
    pub splash: Option<String>,
    pub progress_bar: bool,
    pub premium_tier: u8,
    pub features: Vec<String>,
    pub verification_level: u8,
    pub explicit_content_filter: u8,
    pub mfa_level: u8,
    pub invites_paused_until: Option<u64>,
    pub dms_paused_until: Option<u64>,
    pub extra_emoji_slots: Option<u16>,
}

impl GuildSettings {
    pub fn has(&self, feature: &str) -> bool {
        self.features.iter().any(|known| known == feature)
    }
}

pub fn parse_guild(guild: &Value) -> GuildSettings {
    let id = guild["id"].as_str().unwrap_or_default();
    let field = |key: &str| match &guild[key] {
        Value::Null => &guild["properties"][key],
        found => found,
    };
    let text = |key: &str| field(key).as_str().map(str::to_owned);
    GuildSettings {
        system_channel: text("system_channel_id"),
        system_flags: field("system_channel_flags").as_u64().unwrap_or_default(),
        default_notifications: field("default_message_notifications")
            .as_u64()
            .unwrap_or_default() as u8,
        afk_channel: text("afk_channel_id"),
        afk_timeout: field("afk_timeout").as_u64().unwrap_or(300) as u32,
        banner: field("banner").as_str().map(|hash| ready::banner(id, hash)),
        splash: field("splash").as_str().map(|hash| ready::splash(id, hash)),
        progress_bar: field("premium_progress_bar_enabled")
            .as_bool()
            .unwrap_or_default(),
        premium_tier: field("premium_tier").as_u64().unwrap_or_default() as u8,
        features: field("features")
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|feature| Some(feature.as_str()?.to_owned()))
            .collect(),
        verification_level: field("verification_level").as_u64().unwrap_or_default() as u8,
        explicit_content_filter: field("explicit_content_filter")
            .as_u64()
            .unwrap_or_default() as u8,
        mfa_level: field("mfa_level").as_u64().unwrap_or_default() as u8,
        invites_paused_until: parse_incidents(field("incidents_data")).0,
        dms_paused_until: parse_incidents(field("incidents_data")).1,
        extra_emoji_slots: field("premium_features")["additional_emoji_slots"]
            .as_u64()
            .map(|slots| u16::try_from(slots).unwrap_or(u16::MAX)),
    }
}

pub fn parse_incidents(incidents: &Value) -> (Option<u64>, Option<u64>) {
    let until = |key: &str| {
        incidents[key]
            .as_str()
            .and_then(crate::message::iso_ms)
            .map(|ms| ms / 1000)
    };
    (until("invites_disabled_until"), until("dms_disabled_until"))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Invite {
    pub code: String,
    pub inviter: Option<BannedUser>,
    pub channel: Option<(String, String)>,
    pub channel_type: u64,
    pub uses: u64,
    pub max_uses: u64,
    pub expires: Option<u64>,
    pub roles: Vec<String>,
    pub bypass: bool,
}

impl Invite {
    pub fn voice(&self) -> bool {
        crate::invite::is_voice_channel(self.channel_type)
    }
}

pub fn parse_invite(invite: &Value) -> Option<Invite> {
    let created = invite["created_at"]
        .as_str()
        .and_then(crate::message::iso_ms)
        .unwrap_or_default()
        / 1000;
    let max_age = invite["max_age"].as_u64().unwrap_or_default();
    Some(Invite {
        code: invite["code"].as_str()?.to_owned(),
        inviter: parse_banned_user(&invite["inviter"]),
        channel: invite["channel"]["id"].as_str().map(|id| {
            let name = invite["channel"]["name"].as_str().unwrap_or_default();
            (id.to_owned(), name.to_owned())
        }),
        channel_type: invite["channel"]["type"].as_u64().unwrap_or_default(),
        uses: invite["uses"].as_u64().unwrap_or_default(),
        max_uses: invite["max_uses"].as_u64().unwrap_or_default(),
        expires: (max_age > 0).then_some(created + max_age),
        roles: invite["roles"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|role| role.as_str().or_else(|| role["id"].as_str()))
            .map(str::to_owned)
            .collect(),
        bypass: invite["flags"].as_u64().unwrap_or_default() & INVITE_BYPASS != 0,
    })
}

const INVITE_BYPASS: u64 = 1 << 3;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FoundMember {
    pub user: BannedUser,
    pub nick: Option<String>,
    pub roles: Vec<String>,
    pub joined_at: u64,
    pub timed_out_until: u64,
    pub unusual_dms_until: u64,
    pub flags: u64,
    pub spammer: bool,
    pub bot: bool,
    pub join_source: u8,
    pub invite_code: Option<String>,
    pub integration: Option<String>,
}

const SPAMMER: u64 = 1 << 20;

pub fn parse_members_search(found: &Value) -> (Vec<FoundMember>, Option<u64>) {
    let time = |value: &Value| {
        value
            .as_str()
            .and_then(crate::message::iso_ms)
            .unwrap_or_default()
    };
    let members = found["members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|found| {
            let member = &found["member"];
            let user = &member["user"];
            let user_flags = user["public_flags"]
                .as_u64()
                .or_else(|| user["flags"].as_u64())
                .unwrap_or_default();
            Some(FoundMember {
                user: parse_banned_user(user)?,
                nick: member["nick"]
                    .as_str()
                    .filter(|nick| !nick.is_empty())
                    .map(str::to_owned),
                roles: member["roles"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|role| Some(role.as_str()?.to_owned()))
                    .collect(),
                joined_at: time(&member["joined_at"]),
                timed_out_until: time(&member["communication_disabled_until"]),
                unusual_dms_until: time(&member["unusual_dm_activity_until"]),
                flags: member["flags"].as_u64().unwrap_or_default(),
                spammer: user_flags & SPAMMER != 0,
                bot: user["bot"].as_bool().unwrap_or_default(),
                join_source: found["join_source_type"].as_u64().unwrap_or_default() as u8,
                invite_code: found["source_invite_code"].as_str().map(str::to_owned),
                integration: found["integration_type"].as_str().map(str::to_owned),
            })
        })
        .collect();
    (members, found["total_result_count"].as_u64())
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ban {
    pub user: BannedUser,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BannedUser {
    pub id: String,
    pub username: String,
    pub global_name: Option<String>,
    pub avatar: String,
}

pub fn parse_ban(ban: &Value) -> Option<Ban> {
    Some(Ban {
        user: parse_banned_user(&ban["user"])?,
        reason: ban["reason"]
            .as_str()
            .filter(|reason| !reason.is_empty())
            .map(str::to_owned),
    })
}

pub fn parse_banned_user(user: &Value) -> Option<BannedUser> {
    let id = user["id"].as_str()?;
    Some(BannedUser {
        id: id.to_owned(),
        username: user["username"].as_str().unwrap_or_default().to_owned(),
        global_name: user["global_name"]
            .as_str()
            .filter(|name| !name.is_empty())
            .map(str::to_owned),
        avatar: ready::avatar(id, user["avatar"].as_str()),
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuildEmoji {
    pub id: String,
    pub name: String,
    pub animated: bool,
    pub available: bool,
    pub user: Option<BannedUser>,
}

pub fn parse_emoji(emoji: &Value) -> Option<GuildEmoji> {
    Some(GuildEmoji {
        id: emoji["id"].as_str()?.to_owned(),
        name: emoji["name"].as_str()?.to_owned(),
        animated: emoji["animated"].as_bool().unwrap_or_default(),
        available: emoji["available"].as_bool().unwrap_or(true),
        user: parse_banned_user(&emoji["user"]),
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuildSticker {
    pub id: String,
    pub name: String,
    pub tags: String,
    pub description: String,
    pub format: u8,
    pub available: bool,
    pub user: Option<BannedUser>,
    pub user_id: Option<String>,
}

pub fn parse_sticker(sticker: &Value) -> Option<GuildSticker> {
    let user = parse_banned_user(&sticker["user"]);
    Some(GuildSticker {
        id: sticker["id"].as_str()?.to_owned(),
        name: sticker["name"].as_str()?.to_owned(),
        tags: sticker["tags"].as_str().unwrap_or_default().to_owned(),
        description: sticker["description"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        format: sticker["format_type"].as_u64().unwrap_or(1) as u8,
        available: sticker["available"].as_bool().unwrap_or(true),
        user_id: user
            .as_ref()
            .map(|user| user.id.clone())
            .or_else(|| sticker["user_id"].as_str().map(str::to_owned)),
        user,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Role {
    pub id: String,
    pub name: String,
    pub permissions: u64,
    pub position: i64,
    pub color: u32,
    pub secondary_color: Option<u32>,
    pub tertiary_color: Option<u32>,
    pub hoist: bool,
    pub mentionable: bool,
    pub managed: Option<Managed>,
    pub icon: Option<String>,
    pub unicode_emoji: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Managed {
    Bot,
    Booster,
    Integration,
}

pub fn parse_role(role: &Value) -> Option<Role> {
    let id = role["id"].as_str()?.to_owned();
    let tags = &role["tags"];
    let managed = role["managed"].as_bool().unwrap_or_default().then(|| {
        if tags.get("bot_id").is_some() {
            Managed::Bot
        } else if tags.get("premium_subscriber").is_some() {
            Managed::Booster
        } else {
            Managed::Integration
        }
    });
    let colors = &role["colors"];
    let color = |key: &str| colors[key].as_u64().map(|color| color as u32);
    Some(Role {
        name: role["name"].as_str().unwrap_or_default().to_owned(),
        permissions: role["permissions"]
            .as_str()
            .and_then(|bits| bits.parse().ok())
            .unwrap_or_default(),
        position: role["position"].as_i64().unwrap_or_default(),
        color: color("primary_color")
            .or_else(|| role["color"].as_u64().map(|color| color as u32))
            .unwrap_or_default(),
        secondary_color: color("secondary_color"),
        tertiary_color: color("tertiary_color"),
        hoist: role["hoist"].as_bool().unwrap_or_default(),
        mentionable: role["mentionable"].as_bool().unwrap_or_default(),
        managed,
        icon: role["icon"]
            .as_str()
            .map(|hash| ready::role_icon(&id, hash)),
        unicode_emoji: role["unicode_emoji"]
            .as_str()
            .filter(|emoji| !emoji.is_empty())
            .map(str::to_owned),
        id,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Roles {
    pub roles: Vec<Role>,
    pub counts: std::collections::HashMap<String, u64>,
    pub premium_tier: u8,
    pub features: Vec<String>,
}

pub fn parse_roles_page(guild: &Value, counts: &Value) -> Roles {
    let settings = parse_guild(guild);
    Roles {
        roles: parse_roles(&guild["roles"]),
        counts: counts
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(role, count)| Some((role.clone(), count.as_u64()?)))
            .collect(),
        premium_tier: settings.premium_tier,
        features: settings.features,
    }
}

pub fn parse_roles(roles: &Value) -> Vec<Role> {
    let mut roles: Vec<Role> = roles
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(parse_role)
        .collect();
    roles.sort_by(|a, b| b.position.cmp(&a.position).then(a.id.cmp(&b.id)));
    roles
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn roles_read_highest_first_with_what_manages_them() {
        let roles = parse_roles(&json!([
            {"id": "1", "name": "@everyone", "permissions": "1024", "position": 0, "color": 0},
            {"id": "3", "name": "Bot", "position": 2, "managed": true, "tags": {"bot_id": "9"},
             "colors": {"primary_color": 255, "secondary_color": 65280, "tertiary_color": null}},
            {"id": "2", "name": "Mods", "permissions": "8192", "position": 1, "color": 3447003,
             "hoist": true, "icon": "abc", "unicode_emoji": ""},
        ]));
        let ids: Vec<&str> = roles.iter().map(|role| role.id.as_str()).collect();
        assert_eq!(ids, ["3", "2", "1"]);
        assert_eq!(roles[0].managed, Some(Managed::Bot));
        assert_eq!(
            (
                roles[0].color,
                roles[0].secondary_color,
                roles[0].tertiary_color
            ),
            (255, Some(65280), None)
        );
        assert_eq!((roles[1].permissions, roles[1].color), (8192, 3447003));
        assert!(roles[1].hoist && roles[1].unicode_emoji.is_none());
        assert!(
            roles[1]
                .icon
                .as_deref()
                .unwrap()
                .contains("/role-icons/2/abc.png")
        );
    }

    #[test]
    fn a_profile_reads_as_server_profile_shows_it() {
        let profile = parse_profile(
            "1",
            &json!({"id": "1", "name": "Crew", "icon_hash": "abc", "description": null}),
        );
        assert_eq!(profile.name, "Crew");
        assert_eq!(profile.description, "");
        assert!(profile.icon.unwrap().ends_with("/icons/1/abc.webp?size=128"));
    }

    #[test]
    fn a_guild_reads_from_its_top_or_its_properties() {
        let settings = parse_guild(&json!({"id": "1", "properties": {
            "system_channel_id": "11", "system_channel_flags": 5,
            "default_message_notifications": 1, "afk_channel_id": null,
            "afk_timeout": 900, "banner": "b", "splash": null,
            "premium_progress_bar_enabled": true, "premium_tier": 2,
            "features": ["BANNER", "INVITE_SPLASH"],
        }}));
        assert_eq!(settings.system_channel.as_deref(), Some("11"));
        assert_eq!(
            (settings.system_flags, settings.default_notifications),
            (5, 1)
        );
        assert_eq!(
            (settings.afk_channel.as_deref(), settings.afk_timeout),
            (None, 900)
        );
        assert!(
            settings
                .banner
                .as_deref()
                .unwrap()
                .ends_with("/banners/1/b.webp?size=600")
        );
        assert!(settings.progress_bar && settings.has("BANNER"));
        let update = parse_guild(&json!({"id": "1", "premium_tier": 1, "afk_timeout": 60}));
        assert_eq!((update.premium_tier, update.afk_timeout), (1, 60));
    }

    #[test]
    fn an_invite_marks_voice_channels() {
        let voice = parse_invite(&json!({
            "code": "v",
            "channel": {"id": "10", "name": "General", "type": 2},
        }))
        .unwrap();
        let text = parse_invite(&json!({
            "code": "t",
            "channel": {"id": "11", "name": "builds", "type": 0},
        }))
        .unwrap();
        assert!(voice.voice());
        assert!(!text.voice());
    }
}
