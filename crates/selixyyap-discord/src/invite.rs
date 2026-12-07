use serde_json::{Value, json};

use crate::ready;

const INVITE_HOSTS: [&str; 5] = [
    "discord.com",
    "discordapp.com",
    "canary.discord.com",
    "ptb.discord.com",
    "canary.discordapp.com",
];

pub fn link_code(link: &str) -> Option<&str> {
    let rest = link
        .strip_prefix("https://")
        .or_else(|| link.strip_prefix("http://"))?;
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    let (host, path) = rest.split_once('/')?;
    let path = if host.eq_ignore_ascii_case("discord.gg") {
        path
    } else if INVITE_HOSTS
        .iter()
        .any(|known| host.eq_ignore_ascii_case(known))
    {
        path.strip_prefix("invite/")?
    } else {
        return None;
    };
    let code = path.split(['?', '#']).next()?;
    let code = code
        .strip_suffix('/')
        .or_else(|| code.strip_suffix('.'))
        .unwrap_or(code);
    valid(code).then_some(code)
}

pub fn typed_code(typed: &str) -> Option<&str> {
    let typed = typed.trim();
    if let Some(code) = link_code(typed) {
        return Some(code);
    }
    let code = typed.rsplit('/').next()?;
    let code = code.split(['?', '#']).next()?;
    valid(code).then_some(code)
}

pub(crate) fn valid(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 64
        && code
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    pub code: String,
    pub guild: String,
    pub name: String,
    pub icon: Option<String>,
    pub channel: String,
    pub channel_name: String,
    pub channel_type: u64,
    pub members: Option<u64>,
    pub online: Option<u64>,
}

impl Preview {
    pub fn of(invite: &Value) -> Option<Self> {
        let guild = &invite["guild"];
        let channel = &invite["channel"];
        let id = guild["id"].as_str()?;
        Some(Self {
            code: invite["code"].as_str()?.to_owned(),
            guild: id.to_owned(),
            name: guild["name"].as_str().unwrap_or_default().to_owned(),
            icon: guild["icon"]
                .as_str()
                .map(|hash| ready::server_icon(id, hash)),
            channel: channel["id"].as_str()?.to_owned(),
            channel_name: channel["name"].as_str().unwrap_or_default().to_owned(),
            channel_type: channel["type"].as_u64().unwrap_or_default(),
            members: invite["approximate_member_count"].as_u64(),
            online: invite["approximate_presence_count"].as_u64(),
        })
    }

    pub fn voice(&self) -> bool {
        is_voice_channel(self.channel_type)
    }

    pub fn context(&self, from: JoinFrom) -> Value {
        json!({
            "location": from.location(),
            "location_guild_id": self.guild,
            "location_channel_id": self.channel,
            "location_channel_type": self.channel_type,
        })
    }
}

pub(crate) fn is_voice_channel(channel_type: u64) -> bool {
    matches!(channel_type, VOICE | STAGE)
}

const VOICE: u64 = 2;
const STAGE: u64 = 13;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinFrom {
    Dialog,
    Link,
}

impl JoinFrom {
    fn location(self) -> &'static str {
        match self {
            Self::Dialog => "Join Guild",
            Self::Link => "Desktop Invite Modal",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joined {
    pub guild: String,
    pub channel: String,
    pub verification_form: bool,
}

impl Joined {
    pub fn of(answer: &Value, preview: &Preview) -> Self {
        let text = |value: &Value, or: &str| value.as_str().unwrap_or(or).to_owned();
        Self {
            guild: text(&answer["guild"]["id"], &preview.guild),
            channel: text(&answer["channel"]["id"], &preview.channel),
            verification_form: answer["show_verification_form"] == true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_codes_in_invite_links_as_discords_client_does() {
        assert_eq!(
            link_code("https://discord.gg/Q3fUExJPy5"),
            Some("Q3fUExJPy5")
        );
        assert_eq!(link_code("http://www.discord.gg/abc-123/"), Some("abc-123"));
        assert_eq!(
            link_code("https://discord.com/invite/yapfast"),
            Some("yapfast")
        );
        assert_eq!(
            link_code("https://ptb.discord.com/invite/abc."),
            Some("abc")
        );
        assert_eq!(
            link_code("https://discordapp.com/invite/abc?event=1"),
            Some("abc")
        );
        assert_eq!(link_code("https://discord.gg/abc#top"), Some("abc"));
        assert_eq!(link_code("https://discord.com/channels/1/2"), None);
        assert_eq!(link_code("https://discord.gg/"), None);
        assert_eq!(link_code("https://discord.gg/a/b"), None);
        assert_eq!(link_code("https://example.com/invite/abc"), None);
        assert_eq!(link_code("https://discord.gg.example.com/abc"), None);
        assert_eq!(link_code("discord.gg/abc"), None);
    }

    #[test]
    fn takes_a_typed_link_or_code() {
        assert_eq!(typed_code("  https://discord.gg/abc \n"), Some("abc"));
        assert_eq!(typed_code("abc-123"), Some("abc-123"));
        assert_eq!(typed_code("discord.gg/abc"), Some("abc"));
        assert_eq!(
            typed_code("https://discord.com/invite/abc?event=2"),
            Some("abc")
        );
        assert_eq!(typed_code(""), None);
        assert_eq!(typed_code("two words"), None);
        assert_eq!(typed_code("https://discord.gg/"), None);
    }

    #[test]
    fn previews_an_invite_to_a_servers_channel() {
        let invite = json!({
            "code": "abc",
            "guild": {"id": "10", "name": "Builders", "icon": "hash"},
            "channel": {"id": "11", "name": "general", "type": 0},
            "approximate_member_count": 42,
            "approximate_presence_count": 7,
        });
        let preview = Preview::of(&invite).unwrap();
        assert_eq!(preview.name, "Builders");
        assert!(
            preview
                .icon
                .as_ref()
                .unwrap()
                .contains("/icons/10/hash.webp")
        );
        assert_eq!((preview.members, preview.online), (Some(42), Some(7)));
        assert!(!preview.voice());
        assert_eq!(Preview::of(&json!({"code": "f", "type": 2})), None);
    }

    #[test]
    fn joining_names_the_invites_server_and_channel() {
        let invite = json!({
            "code": "abc",
            "guild": {"id": "10", "name": "Builders"},
            "channel": {"id": "11", "name": "voice", "type": 2},
        });
        let preview = Preview::of(&invite).unwrap();
        assert!(preview.voice());
        assert_eq!(
            preview.context(JoinFrom::Dialog),
            json!({
                "location": "Join Guild",
                "location_guild_id": "10",
                "location_channel_id": "11",
                "location_channel_type": 2,
            })
        );
        assert_eq!(
            preview.context(JoinFrom::Link)["location"],
            "Desktop Invite Modal"
        );
        let joined = Joined::of(&json!({"show_verification_form": true}), &preview);
        assert_eq!(
            (joined.guild.as_str(), joined.channel.as_str()),
            ("10", "11")
        );
        assert!(joined.verification_form);
    }
}
