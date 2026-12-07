use serde_json::Value;

use crate::{
    mutual_friends::mutual_friends,
    message::{Tag, iso_ms, snowflake_ms},
    activity, profile_effect, ready,
};

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Profile {
    pub user_id: String,
    pub name: String,
    pub username: String,
    pub avatar: String,
    pub banner: Option<String>,
    pub accent: Option<u32>,
    pub pronouns: Option<String>,
    pub bio: Option<String>,
    pub roles: Vec<String>,
    pub joined: Option<u64>,
    pub created: u64,
    pub mutual_servers: Vec<MutualServer>,
    pub mutual_friends: Vec<MutualFriend>,
    #[serde(default)]
    pub tag: Option<Tag>,
    #[serde(default)]
    pub badges: Vec<Badge>,
    #[serde(default)]
    pub effect: Option<String>,
    #[serde(default)]
    pub theme: Option<[u32; 2]>,
    #[serde(default)]
    pub premium_type: Option<u8>,
    #[serde(default)]
    pub private: bool,
    #[serde(default)]
    pub connections: Vec<Connection>,
    #[serde(default)]
    pub widgets: Vec<crate::widgets::Widget>,
    #[serde(default)]
    pub wishlist: Option<crate::wishlist::Place>,
    #[serde(default)]
    pub frame: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FrameLayer {
    pub src: String,
    pub kind: String,
    pub anchor: String,
    pub front: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    pub layers: Vec<FrameLayer>,
    pub inner_width: u32,
    pub overflow_top: u32,
    pub overflow_bottom: u32,
    pub overflow_horizontal: u32,
}

pub fn frame_sku(value: &Value, guild: bool) -> Option<String> {
    let in_profile = |profile: &Value| {
        profile["collectibles"]
            .as_array()?
            .iter()
            .find(|item| item["type"] == 3 || item["type"] == "profile_frame")?["sku_id"]
            .as_str()
            .map(str::to_owned)
    };
    guild
        .then(|| in_profile(&value["guild_member_profile"]))
        .flatten()
        .or_else(|| in_profile(&value["user_profile"]))
}

pub fn frame(product: &Value) -> Option<Frame> {
    let item = product["items"]
        .as_array()?
        .iter()
        .find(|item| item["layers"].is_array())?;
    let sku = text(&item["sku_id"]).or_else(|| text(&product["sku_id"]))?;
    let mut layers: Vec<FrameLayer> = item["layers"]
        .as_array()?
        .iter()
        .filter_map(|layer| {
            let id = text(&layer["id"])?;
            Some(FrameLayer {
                src: format!(
                    "{}/media/v1/collectibles-shop/{sku}/{id}/static",
                    ready::cdn()
                ),
                kind: text(&layer["type"])?.to_owned(),
                anchor: text(&layer["anchor"]).unwrap_or("center").to_owned(),
                front: layer["order"] != "back",
            })
        })
        .collect();
    layers.sort_by_key(|layer| layer.front);
    let measure = |key: &str| {
        item[key]
            .as_u64()
            .and_then(|value| u32::try_from(value).ok())
    };
    Some(Frame {
        layers,
        inner_width: measure("inner_width").filter(|width| *width > 0)?,
        overflow_top: measure("overflow_top").unwrap_or(0),
        overflow_bottom: measure("overflow_bottom").unwrap_or(0),
        overflow_horizontal: measure("overflow_horizontal").unwrap_or(0),
    })
    .filter(|frame| !frame.layers.is_empty())
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentEntry {
    pub title: String,
    pub subtitle: String,
    pub picture: Option<String>,
    pub music: bool,
    pub at: Option<u64>,
}

pub fn recent_entries(value: &Value) -> Vec<RecentEntry> {
    const PLAYED_GAME: u64 = 1;
    const WATCHED_MEDIA: u64 = 2;
    const TOP_GAME: u64 = 3;
    const LISTENED_SESSION: u64 = 5;
    value["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let extra = &entry["extra"];
            let at = entry["ended_at"]
                .as_str()
                .or_else(|| entry["started_at"].as_str())
                .and_then(iso_ms)
                .or_else(|| text(&entry["id"]).map(snowflake_ms).filter(|ms| *ms > 0));
            match entry["content_type"].as_u64()? {
                LISTENED_SESSION => {
                    let media = &extra["entries"][0]["media"];
                    Some(RecentEntry {
                        title: text(&media["title"])?.to_owned(),
                        subtitle: text(&media["artists"][0]["name"])
                            .unwrap_or_default()
                            .to_owned(),
                        picture: text(&media["image_url"]).map(str::to_owned),
                        music: true,
                        at,
                    })
                }
                WATCHED_MEDIA => Some(RecentEntry {
                    title: text(&extra["media_title"])?.to_owned(),
                    at,
                    ..Default::default()
                }),
                PLAYED_GAME | TOP_GAME => Some(RecentEntry {
                    title: text(&extra["game_name"])?.to_owned(),
                    picture: text(&extra["application_id"])
                        .and_then(activity::application_icon)
                        .map(String::from),
                    at,
                    ..Default::default()
                }),
                _ => None,
            }
        })
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Connection {
    pub kind: String,
    pub name: String,
    pub verified: bool,
    pub url: Option<String>,
    #[serde(default)]
    pub since: Option<u64>,
}

fn connection_url(kind: &str, id: &str, name: &str) -> Option<String> {
    Some(match kind {
        "steam" => format!("https://steamcommunity.com/profiles/{id}"),
        "twitch" => format!("https://twitch.tv/{name}"),
        "github" => format!("https://github.com/{name}"),
        "youtube" => format!("https://www.youtube.com/channel/{id}"),
        "twitter" | "x" => format!("https://twitter.com/{name}"),
        "reddit" => format!("https://reddit.com/u/{name}"),
        "spotify" => format!("https://open.spotify.com/user/{id}"),
        "tiktok" => format!("https://tiktok.com/@{name}"),
        "bluesky" => format!("https://bsky.app/profile/{name}"),
        _ => return None,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Badge {
    pub id: String,
    pub description: String,
    pub icon: String,
    pub link: Option<String>,
    #[serde(default)]
    pub level_icon: Option<String>,
    #[serde(default)]
    pub level: Option<BadgeLevel>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BadgeLevel {
    pub kind: Option<String>,
    pub title: String,
    pub progress: String,
    pub picture: String,
}

pub fn with_levels(badges: &mut [Badge], value: &Value) {
    for entry in value["badges"].as_array().into_iter().flatten() {
        if entry["owned"].as_bool() == Some(false) {
            continue;
        }
        let (Some(name), Some(progress)) = (text(&entry["name"]), text(&entry["info_label"]))
        else {
            continue;
        };
        let tier = entry["tiers"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|tier| tier["key"].as_str() == entry["current_tier"].as_str());
        let picture = [
            tier.map(|tier| &tier["complex_icon_static_url"]),
            Some(&entry["complex_icon_static_url"]),
            Some(&entry["simple_icon_url"]),
        ]
        .into_iter()
        .flatten()
        .find_map(text);
        let Some(picture) = picture else { continue };
        let level = BadgeLevel {
            kind: tier.map(|_| name.to_owned()),
            title: tier
                .and_then(|tier| text(&tier["name"]))
                .unwrap_or(name)
                .to_owned(),
            progress: progress.to_owned(),
            picture: picture.to_owned(),
        };
        let simple = text(&entry["simple_icon_url"]);
        let raster = text(&entry["simple_icon_raster_url"]);
        let badge = badges.iter_mut().find(|badge| {
            simple.is_some() && badge.level_icon.as_deref() == simple
                || raster.is_some_and(|raster| raster == badge.icon)
        });
        if let Some(badge) = badge {
            badge.level = Some(level);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MutualServer {
    pub id: String,
    pub nick: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MutualFriend {
    pub id: String,
    pub name: String,
    pub avatar: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnProfile {
    pub name: String,
    pub pronouns: String,
    pub bio: String,
    pub avatar: Option<String>,
    pub banner: Option<String>,
    pub accent: Option<u32>,
    pub fallback: Profile,
}

pub const PICTURE_LIMIT: u64 = 10 * 1024 * 1024;

pub fn parse_server(value: &Value, guild: &str) -> Option<OwnProfile> {
    let main = parse(value, None)?;
    let (server, member) = (&value["guild_member_profile"], &value["guild_member"]);
    let owned = |value: &Value| text(value).map(str::to_owned).unwrap_or_default();
    Some(OwnProfile {
        name: owned(&member["nick"]),
        pronouns: owned(&server["pronouns"]),
        bio: text(&server["bio"])
            .or_else(|| text(&member["bio"]))
            .map(str::to_owned)
            .unwrap_or_default(),
        avatar: text(&member["avatar"])
            .map(|hash| ready::member_avatar(guild, &main.user_id, hash)),
        banner: text(&server["banner"])
            .or_else(|| text(&member["banner"]))
            .map(|hash| ready::member_banner(guild, &main.user_id, hash)),
        accent: None,
        fallback: main,
    })
}

pub fn parse_main(value: &Value) -> Option<OwnProfile> {
    let profile = parse(value, None)?;
    let (user, own) = (&value["user"], &value["user_profile"]);
    let id = profile.user_id.clone();
    let fallback = Profile {
        name: profile.username.clone(),
        avatar: ready::avatar(&id, None),
        banner: None,
        accent: None,
        pronouns: None,
        bio: None,
        ..profile.clone()
    };
    Some(OwnProfile {
        name: user["global_name"].as_str().unwrap_or_default().to_owned(),
        pronouns: profile.pronouns.unwrap_or_default(),
        bio: profile.bio.unwrap_or_default(),
        avatar: text(&user["avatar"]).map(|hash| ready::avatar(&id, Some(hash))),
        banner: profile.banner,
        accent: color(&own["accent_color"]).or_else(|| color(&user["accent_color"])),
        fallback,
    })
}

fn color(value: &Value) -> Option<u32> {
    value.as_u64().and_then(|color| u32::try_from(color).ok())
}

fn theme_colors(value: &Value) -> Option<[u32; 2]> {
    let colors = value.as_array()?;
    Some([color(colors.first()?)?, color(colors.get(1)?)?])
}

fn text(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| !text.trim().is_empty())
}

pub fn parse(value: &Value, guild: Option<&str>) -> Option<Profile> {
    let user = &value["user"];
    let id = user["id"].as_str()?.to_owned();
    let own = &value["user_profile"];
    let (server, member) = match guild {
        Some(_) => (&value["guild_member_profile"], &value["guild_member"]),
        None => (&Value::Null, &Value::Null),
    };
    let name = text(&member["nick"])
        .or_else(|| ready::display_name(user))
        .unwrap_or("Discord user")
        .to_owned();
    let avatar = match (guild, text(&member["avatar"])) {
        (Some(guild), Some(hash)) => ready::member_avatar(guild, &id, hash),
        _ => ready::avatar(&id, user["avatar"].as_str()),
    };
    let banner = match (guild, text(&server["banner"])) {
        (Some(guild), Some(hash)) => Some(ready::member_banner(guild, &id, hash)),
        _ => text(&own["banner"])
            .or_else(|| text(&user["banner"]))
            .map(|hash| ready::banner(&id, hash)),
    };
    Some(Profile {
        name,
        username: user["username"].as_str().unwrap_or_default().to_owned(),
        avatar,
        banner,
        accent: color(&server["accent_color"])
            .or_else(|| color(&own["accent_color"]))
            .or_else(|| color(&user["accent_color"])),
        pronouns: text(&server["pronouns"])
            .or_else(|| text(&own["pronouns"]))
            .map(str::to_owned),
        bio: text(&server["bio"])
            .or_else(|| text(&own["bio"]))
            .or_else(|| text(&user["bio"]))
            .map(str::to_owned),
        roles: member["roles"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|role| role.as_str().map(str::to_owned))
            .collect(),
        joined: member["joined_at"].as_str().and_then(iso_ms),
        created: snowflake_ms(&id),
        mutual_servers: value["mutual_guilds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|guild| {
                Some(MutualServer {
                    id: guild["id"].as_str()?.to_owned(),
                    nick: text(&guild["nick"]).map(str::to_owned),
                })
            })
            .collect(),
        mutual_friends: mutual_friends(&value["mutual_friends"]),
        tag: Tag::parse(&user["primary_guild"]),
        effect: profile_effect::sku(value, guild.is_some()),
        theme: theme_colors(&server["theme_colors"]).or_else(|| theme_colors(&own["theme_colors"])),
        premium_type: value["premium_type"]
            .as_u64()
            .and_then(|tier| u8::try_from(tier).ok()),
        private: value["private"].as_bool().unwrap_or(false),
        badges: value["badges"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|badge| {
                Some(Badge {
                    id: text(&badge["id"])?.to_owned(),
                    description: text(&badge["description"])?.to_owned(),
                    icon: ready::badge_icon(text(&badge["icon"])?),
                    link: text(&badge["link"]).map(str::to_owned),
                    level_icon: text(&badge["simple_icon_url"]).map(str::to_owned),
                    level: None,
                })
            })
            .collect(),
        connections: value["connected_accounts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|account| {
                let kind = text(&account["type"])?;
                let name = text(&account["name"])?;
                let id = account["id"].as_str().unwrap_or_default();
                Some(Connection {
                    kind: kind.to_owned(),
                    name: name.to_owned(),
                    verified: account["verified"].as_bool().unwrap_or(false),
                    url: connection_url(kind, id, name),
                    since: account["metadata"]["created_at"].as_str().and_then(iso_ms),
                })
            })
            .collect(),
        widgets: crate::widgets::parse(value),
        wishlist: crate::wishlist::place(value),
        frame: frame_sku(value, guild.is_some()),
        user_id: id,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_frame_comes_from_its_collectible_with_the_back_layers_first() {
        let profile = json!({"user_profile": {"collectibles": [
            {"type": 1, "sku_id": "8"},
            {"type": 3, "sku_id": "9"},
        ]}, "guild_member_profile": {"collectibles": [
            {"type": "profile_frame", "sku_id": "10"},
        ]}});
        assert_eq!(frame_sku(&profile, false).as_deref(), Some("9"));
        assert_eq!(
            frame_sku(&profile, true).as_deref(),
            Some("10"),
            "the server's wins"
        );
        assert_eq!(frame_sku(&json!({"user_profile": {}}), false), None);
        let layers = frame(&json!({"sku_id": "9", "items": [{
            "sku_id": "9",
            "inner_width": 1200,
            "overflow_top": 304,
            "layers": [
                {"id": "a", "type": "staple", "order": "front", "anchor": "top"},
                {"id": "b", "type": "border", "order": "back"},
            ],
        }]}))
        .unwrap()
        .layers;
        assert_eq!(layers[0].kind, "border");
        assert_eq!(layers[0].anchor, "center");
        assert!(!layers[0].front && layers[1].front);
        assert!(
            layers[1]
                .src
                .ends_with("/media/v1/collectibles-shop/9/a/static")
        );
        assert_eq!(
            frame(&json!({"items": [{"sku_id": "8", "effects": []}]})),
            None
        );
    }

    #[test]
    fn a_frame_keeps_its_own_measures() {
        let product = |width: Value| {
            json!({"items": [{
                "sku_id": "9",
                "inner_width": width,
                "overflow_top": 304,
                "overflow_bottom": 212,
                "overflow_horizontal": 56,
                "layers": [{"id": "a", "type": "border"}],
            }]})
        };
        let read = frame(&product(json!(1200))).unwrap();
        assert_eq!(
            (
                read.inner_width,
                read.overflow_top,
                read.overflow_bottom,
                read.overflow_horizontal,
            ),
            (1200, 304, 212, 56)
        );
        assert_eq!(frame(&product(json!(0))), None, "no width, no scale");
    }

    #[test]
    fn recent_activity_reads_songs_and_games_and_leaves_the_rest() {
        let entries = recent_entries(&json!({"entries": [
            {"content_type": 5, "ended_at": "2026-10-27T00:00:00+00:00", "extra": {"entries": [{"media": {
                "title": "A song", "artists": [{"name": "A band"}], "image_url": "https://art",
            }}]}},
            {"content_type": 1, "extra": {"game_name": "A game", "application_id": "42"}},
            {"content_type": 7, "extra": {}},
        ]}));
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].subtitle, "A band");
        assert!(entries[0].music && entries[0].at.is_some());
        assert_eq!(entries[1].title, "A game");
        let icon = activity::application_icon("42").map(String::from);
        assert_eq!(entries[1].picture, icon);
    }

    #[test]
    fn a_listening_session_is_dated_by_its_id() {
        let outbox = json!({"entries": [{
            "id": "1522378878083924051", "content_type": 5,
            "expires_at": "2026-11-04T23:42:33+00:00",
            "extra": {"last_update": "2026-11-04T23:12:33+00:00", "entries": [
                {"media": {"title": "Song", "artists": [{"name": "Band"}]}},
            ]},
        }]});
        let entries = recent_entries(&outbox);
        assert_eq!(entries[0].at, Some(snowflake_ms("1522378878083924051")));
    }

    #[test]
    fn the_servers_profile_wins_over_their_own() {
        let answer = json!({
            "user": {"id": "1400000000000000200", "username": "ann", "global_name": "Ann",
                     "avatar": "abc", "banner": null, "accent_color": 16711680},
            "user_profile": {"bio": "Hi, I'm **Ann**", "pronouns": "she/her", "banner": "def",
                             "accent_color": null},
            "guild_member_profile": {"guild_id": "10", "bio": "", "pronouns": "", "banner": "ghi",
                                     "accent_color": 255},
            "guild_member": {"nick": "Annie", "avatar": null, "roles": ["30", "31"],
                             "joined_at": "2026-09-01T09:00:00.000000+00:00"},
            "mutual_guilds": [{"id": "10", "nick": "Annie"}, {"id": "11", "nick": null}],
            "mutual_friends": [{"id": "3", "username": "bob", "global_name": "Bob"}],
        });
        let profile = parse(&answer, Some("10")).unwrap();
        assert_eq!(profile.name, "Annie");
        assert_eq!(profile.username, "ann");
        assert!(
            profile
                .avatar
                .ends_with("/avatars/1400000000000000200/abc.webp?size=128")
        );
        assert!(
            profile
                .banner
                .as_deref()
                .unwrap()
                .ends_with("/guilds/10/users/1400000000000000200/banners/ghi.webp?size=600")
        );
        assert_eq!(profile.accent, Some(255));
        assert_eq!(
            profile.pronouns.as_deref(),
            Some("she/her"),
            "an empty server one falls back"
        );
        assert_eq!(profile.bio.as_deref(), Some("Hi, I'm **Ann**"));
        assert_eq!(profile.roles, ["30", "31"]);
        assert_eq!(profile.joined, Some(1_788_253_200_000));
        assert_eq!(profile.created, 1_753_856_410_742);
        assert_eq!(
            profile.mutual_servers,
            [
                MutualServer {
                    id: "10".into(),
                    nick: Some("Annie".into())
                },
                MutualServer {
                    id: "11".into(),
                    nick: None
                }
            ]
        );
        assert_eq!(profile.mutual_friends[0].id, "3");
        assert_eq!(profile.mutual_friends[0].name, "Bob");
        assert!(profile.mutual_friends[0].avatar.contains("/embed/avatars/"));

        let own = parse_server(&answer, "10").unwrap();
        assert_eq!(own.name, "Annie");
        assert_eq!(own.pronouns, "", "the main profile's shows instead");
        assert_eq!(own.bio, "");
        assert_eq!(own.avatar, None);
        assert!(
            own.banner
                .as_deref()
                .unwrap()
                .ends_with("/guilds/10/users/1400000000000000200/banners/ghi.webp?size=600")
        );
        assert_eq!(own.fallback.name, "Ann");
        assert_eq!(own.fallback.pronouns.as_deref(), Some("she/her"));

        let main = parse_main(&answer).unwrap();
        assert_eq!(main.name, "Ann");
        assert_eq!(main.pronouns, "she/her");
        assert_eq!(main.bio, "Hi, I'm **Ann**");
        assert!(
            main.avatar
                .as_deref()
                .unwrap()
                .contains("/avatars/1400000000000000200/abc.webp")
        );
        assert!(
            main.banner
                .as_deref()
                .unwrap()
                .ends_with("/banners/1400000000000000200/def.webp?size=600")
        );
        assert_eq!(
            main.accent,
            Some(16_711_680),
            "the user's, as the profile's is null"
        );
        assert_eq!(main.fallback.name, "ann");
        assert!(main.fallback.avatar.contains("/embed/avatars/"));
        assert_eq!((main.fallback.bio, main.fallback.banner), (None, None));

        let profile = parse(&answer, None).unwrap();
        assert!(
            profile
                .banner
                .as_deref()
                .unwrap()
                .ends_with("/banners/1400000000000000200/def.webp?size=600")
        );
        assert_eq!(profile.accent, Some(16_711_680));
    }

    #[test]
    fn a_profile_lists_its_badges_in_discords_order() {
        let answer = json!({
            "user": {"id": "1400000000000000200", "username": "ann"},
            "badges": [
                {"id": "hypesquad_house_1", "description": "HypeSquad Bravery",
                 "icon": "8a88d63823d8a71cd5e390baa45efa02",
                 "link": "https://support.discord.com/hc/en-us/articles/360035962891"},
                {"id": "active_developer", "description": "Active Developer",
                 "icon": "6bdc42827a38498929a4920da12695d9"},
                {"id": "broken", "description": "", "icon": "abc"},
                {"id": "no_icon", "description": "No icon"},
            ],
        });
        let profile = parse(&answer, None).unwrap();
        let ids: Vec<_> = profile
            .badges
            .iter()
            .map(|badge| badge.id.as_str())
            .collect();
        assert_eq!(
            ids,
            ["hypesquad_house_1", "active_developer"],
            "one without a description or a picture is left out"
        );
        assert_eq!(profile.badges[0].description, "HypeSquad Bravery");
        assert!(
            profile.badges[0]
                .icon
                .ends_with("/badge-icons/8a88d63823d8a71cd5e390baa45efa02.png")
        );
        assert!(profile.badges[0].link.is_some());
        assert_eq!(profile.badges[1].link, None);

        let none = json!({"user": {"id": "1", "username": "bob"}, "badges": null});
        assert!(parse(&none, None).unwrap().badges.is_empty());
    }

    #[test]
    fn a_levelling_badge_takes_its_level_from_the_badges_answer() {
        let mut profile = parse(
            &json!({
                "user": {"id": "1", "username": "bob"},
                "badges": [
                    {"id": "game_time", "description": "Spielzeit", "icon": "aaa",
                     "simple_icon_url": "https://cdn.example/ironclad.svg"},
                    {"id": "quest_completed", "description": "Quest abgeschlossen", "icon": "7d9a"},
                    {"id": "premium", "description": "Abonnent seit 06.05.26", "icon": "ccc"},
                ],
            }),
            None,
        )
        .unwrap();
        let quests_raster = ready::badge_icon("7d9a");
        with_levels(
            &mut profile.badges,
            &json!({"badges": [
                {"name": "Spielzeit", "info_label": "1.816 Stunden gespielt", "owned": true,
                 "simple_icon_url": "https://cdn.example/ironclad.svg",
                 "current_tier": "ironclad",
                 "tiers": [
                     {"key": "casual", "name": "Locker", "complex_icon_static_url": "https://cdn.example/casual.svg"},
                     {"key": "ironclad", "name": "Eisern", "complex_icon_static_url": "https://cdn.example/big.svg"},
                 ]},
                {"name": "Quests", "info_label": "7 Quests Abgeschlossen", "owned": true,
                 "simple_icon_url": "https://cdn.example/quest.svg", "simple_icon_raster_url": quests_raster},
                {"name": "Streaming", "info_label": "1 Stunde", "owned": false,
                 "simple_icon_url": "https://cdn.example/none.svg"},
            ]}),
        );
        let time = profile.badges[0].level.as_ref().unwrap();
        assert_eq!(time.kind.as_deref(), Some("Spielzeit"));
        assert_eq!(time.title, "Eisern");
        assert_eq!(time.progress, "1.816 Stunden gespielt");
        assert_eq!(time.picture, "https://cdn.example/big.svg");
        let quests = profile.badges[1].level.as_ref().unwrap();
        assert_eq!(
            (quests.kind.as_deref(), quests.title.as_str()),
            (None, "Quests")
        );
        assert_eq!(quests.picture, "https://cdn.example/quest.svg");
        assert_eq!(profile.badges[2].level, None);
    }

    #[test]
    fn reads_the_theme_the_server_or_the_person_set() {
        let answer = json!({
            "user": {"id": "1400000000000000200", "username": "ann"},
            "user_profile": {"theme_colors": [1052945, 6631526]},
            "guild_member_profile": {"guild_id": "10", "theme_colors": null},
        });
        assert_eq!(
            parse(&answer, Some("10")).unwrap().theme,
            Some([1052945, 6631526])
        );
        let own = json!({"user": {"id": "1"}, "user_profile": {"theme_colors": [1]}});
        assert_eq!(parse(&own, None).unwrap().theme, None, "needs both");
        assert_eq!(
            parse(&json!({"user": {"id": "1"}}), None).unwrap().theme,
            None
        );
    }
}
