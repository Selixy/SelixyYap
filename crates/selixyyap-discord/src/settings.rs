use base64::Engine;
use serde_json::{Value, json};

const STATUS: u64 = 11;
const VOICE_AND_VIDEO: u64 = 5;
const VOICE_AFK_TIMEOUT: u64 = 6;
const VOICE_DISABLE_STREAM_PREVIEWS: u64 = 10;
const STATUS_STATUS: u64 = 1;
const STATUS_CUSTOM: u64 = 2;
const STATUS_SHOW_GAME: u64 = 3;
const TEXT_AND_IMAGES: u64 = 6;
const VIEW_NSFW_COMMANDS: u64 = 23;
const STATUS_EXPIRES: u64 = 4;
const STATUS_CREATED: u64 = 5;
const CUSTOM_TEXT: u64 = 1;
const CUSTOM_EMOJI_ID: u64 = 2;
const CUSTOM_EMOJI_NAME: u64 = 3;
const CUSTOM_EXPIRES: u64 = 4;
const CUSTOM_CREATED: u64 = 5;
const GUILD_FOLDERS: u64 = 14;
const FOLDERS: u64 = 1;
const GUILD_POSITIONS: u64 = 2;
const FOLDER_GUILDS: u64 = 1;
const FOLDER_ID: u64 = 2;
const FOLDER_NAME: u64 = 3;
const FOLDER_COLOR: u64 = 4;

pub(crate) const VARINT: u64 = 0;
const FIXED64: u64 = 1;
const BYTES: u64 = 2;
const FIXED32: u64 = 5;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CustomStatus {
    pub text: String,
    pub emoji_name: Option<String>,
    pub emoji_id: Option<String>,
    pub expires_at_ms: Option<u64>,
}

impl CustomStatus {
    pub fn is_empty(&self) -> bool {
        self.text.is_empty() && self.emoji_name.is_none() && self.emoji_id.is_none()
    }

    pub fn expired(&self, now_ms: u64) -> bool {
        self.expires_at_ms.is_some_and(|expires| expires <= now_ms)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusSettings {
    pub status: Option<String>,
    pub custom: Option<Option<CustomStatus>>,
    pub afk_timeout: Option<u64>,
    pub show_game: Option<bool>,
    pub nsfw_commands_in_dms: Option<bool>,
    pub stream_previews_disabled: Option<bool>,
}

pub fn read(encoded: &str) -> StatusSettings {
    let Ok(data) = base64::engine::general_purpose::STANDARD.decode(encoded) else {
        return StatusSettings::default();
    };
    let afk_timeout = message(&data, VOICE_AND_VIDEO)
        .and_then(|voice| message(voice, VOICE_AFK_TIMEOUT))
        .map(|wrapper| {
            fields(wrapper)
                .find_map(|(number, value)| match value {
                    Field::Varint(seconds) if number == 1 => Some(seconds),
                    _ => None,
                })
                .unwrap_or(0)
        });
    let nsfw_commands_in_dms = message(&data, TEXT_AND_IMAGES)
        .and_then(|text| message(text, VIEW_NSFW_COMMANDS))
        .map(bool_value);
    let stream_previews_disabled = message(&data, VOICE_AND_VIDEO)
        .map(|voice| message(voice, VOICE_DISABLE_STREAM_PREVIEWS).is_some_and(bool_value));
    let mut settings = StatusSettings {
        afk_timeout,
        nsfw_commands_in_dms,
        stream_previews_disabled,
        ..StatusSettings::default()
    };
    let Some(status) = message(&data, STATUS) else {
        return settings;
    };
    settings.custom = Some(None);
    for (number, value) in fields(status) {
        match (number, value) {
            (STATUS_STATUS, Field::Bytes(wrapper)) => {
                settings.status = fields(wrapper).find_map(|(number, value)| match value {
                    Field::Bytes(text) if number == 1 => {
                        Some(String::from_utf8_lossy(text).into_owned())
                    }
                    _ => None,
                });
            }
            (STATUS_CUSTOM, Field::Bytes(custom)) => {
                let mut status = CustomStatus::default();
                for (number, value) in fields(custom) {
                    match (number, value) {
                        (CUSTOM_TEXT, Field::Bytes(text)) => {
                            status.text = String::from_utf8_lossy(text).into_owned();
                        }
                        (CUSTOM_EMOJI_ID, Field::Fixed64(id)) if id != 0 => {
                            status.emoji_id = Some(id.to_string());
                        }
                        (CUSTOM_EMOJI_NAME, Field::Bytes(name)) if !name.is_empty() => {
                            status.emoji_name = Some(String::from_utf8_lossy(name).into_owned());
                        }
                        (CUSTOM_EXPIRES, Field::Fixed64(at)) if at != 0 => {
                            status.expires_at_ms = Some(at);
                        }
                        _ => {}
                    }
                }
                settings.custom = Some((!status.is_empty()).then_some(status));
            }
            (STATUS_SHOW_GAME, Field::Bytes(wrapper)) => {
                settings.show_game = Some(bool_value(wrapper));
            }
            _ => {}
        }
    }
    settings
}

fn bool_value(wrapper: &[u8]) -> bool {
    fields(wrapper)
        .any(|(number, value)| number == 1 && matches!(value, Field::Varint(on) if on != 0))
}

pub(crate) fn message(data: &[u8], number: u64) -> Option<&[u8]> {
    fields(data)
        .filter_map(|(field, value)| match value {
            Field::Bytes(bytes) if field == number => Some(bytes),
            _ => None,
        })
        .last()
}

pub(crate) fn without(message: &[u8], number: u64) -> Vec<u8> {
    let mut kept = Vec::with_capacity(message.len());
    for (field, value) in fields(message) {
        if field != number {
            put_field(&mut kept, field, &value);
        }
    }
    kept
}

pub fn write_stream_previews(current: &str, disabled: bool) -> String {
    let data = base64::engine::general_purpose::STANDARD
        .decode(current)
        .unwrap_or_default();
    let voice = message(&data, VOICE_AND_VIDEO).unwrap_or_default();
    let mut voice = without(voice, VOICE_DISABLE_STREAM_PREVIEWS);
    let mut wrapper = Vec::new();
    if disabled {
        put_varint(&mut wrapper, 1 << 3 | VARINT);
        put_varint(&mut wrapper, 1);
    }
    put_bytes(&mut voice, VOICE_DISABLE_STREAM_PREVIEWS, &wrapper);
    let mut settings = Vec::new();
    put_bytes(&mut settings, VOICE_AND_VIDEO, &voice);
    base64::engine::general_purpose::STANDARD.encode(settings)
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Folder {
    pub id: String,
    pub name: Option<String>,
    pub color: Option<u32>,
    pub servers: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerList {
    pub order: Vec<String>,
    pub folders: Vec<Folder>,
}

impl ServerList {
    pub fn of(entries: &[Folder]) -> Self {
        Self {
            order: entries
                .iter()
                .flat_map(|entry| entry.servers.iter().cloned())
                .collect(),
            folders: entries
                .iter()
                .filter(|entry| !entry.id.is_empty())
                .cloned()
                .collect(),
        }
    }
}

pub fn server_list(encoded: &str) -> Option<ServerList> {
    let data = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()?;
    let folders = fields(&data).find_map(|(number, value)| match value {
        Field::Bytes(bytes) if number == GUILD_FOLDERS => Some(bytes),
        _ => None,
    })?;
    let mut list = ServerList::default();
    let mut positions = Vec::new();
    for (number, value) in fields(folders) {
        match (number, value) {
            (FOLDERS, Field::Bytes(entry)) => {
                let mut folder = Folder::default();
                let mut id = None;
                for (number, value) in fields(entry) {
                    match (number, value) {
                        (FOLDER_GUILDS, value) => folder
                            .servers
                            .extend(fixed64s(value).into_iter().map(|id| id.to_string())),
                        (FOLDER_ID, Field::Bytes(wrapper)) => id = Some(wrapped_varint(wrapper)),
                        (FOLDER_NAME, Field::Bytes(wrapper)) => {
                            folder.name = fields(wrapper)
                                .find_map(|(number, value)| match value {
                                    Field::Bytes(text) if number == 1 => {
                                        Some(String::from_utf8_lossy(text).into_owned())
                                    }
                                    _ => None,
                                })
                                .filter(|name| !name.trim().is_empty());
                        }
                        (FOLDER_COLOR, Field::Bytes(wrapper)) => {
                            folder.color = u32::try_from(wrapped_varint(wrapper)).ok();
                        }
                        _ => {}
                    }
                }
                list.order.extend(folder.servers.iter().cloned());
                if let Some(id) = id
                    && !folder.servers.is_empty()
                {
                    folder.id = id.to_string();
                    list.folders.push(folder);
                }
            }
            (GUILD_POSITIONS, value) => positions.extend(fixed64s(value)),
            _ => {}
        }
    }
    if list.order.is_empty() {
        list.order = positions.into_iter().map(|id| id.to_string()).collect();
    }
    Some(list)
}

pub(crate) fn wrapped_varint(wrapper: &[u8]) -> u64 {
    fields(wrapper)
        .find_map(|(number, value)| match value {
            Field::Varint(value) if number == 1 => Some(value),
            _ => None,
        })
        .unwrap_or_default()
}

#[cfg(test)]
pub(crate) fn write_server_order(folders: &[&[u64]]) -> String {
    let entries: Vec<_> = folders
        .iter()
        .map(|servers| Folder {
            servers: servers.iter().map(u64::to_string).collect(),
            ..Folder::default()
        })
        .collect();
    write_server_list(&entries)
}

pub fn write_server_list(entries: &[Folder]) -> String {
    let mut message = Vec::new();
    for entry in entries {
        let packed: Vec<u8> = entry
            .servers
            .iter()
            .filter_map(|id| id.parse::<u64>().ok())
            .flat_map(u64::to_le_bytes)
            .collect();
        let mut folder = Vec::new();
        put_bytes(&mut folder, FOLDER_GUILDS, &packed);
        if let Ok(id) = entry.id.parse::<u64>() {
            let mut wrapper = Vec::new();
            put_varint(&mut wrapper, 1 << 3 | VARINT);
            put_varint(&mut wrapper, id);
            put_bytes(&mut folder, FOLDER_ID, &wrapper);
        }
        if let Some(name) = &entry.name {
            let mut wrapper = Vec::new();
            put_bytes(&mut wrapper, 1, name.as_bytes());
            put_bytes(&mut folder, FOLDER_NAME, &wrapper);
        }
        if let Some(color) = entry.color {
            let mut wrapper = Vec::new();
            put_varint(&mut wrapper, 1 << 3 | VARINT);
            put_varint(&mut wrapper, u64::from(color));
            put_bytes(&mut folder, FOLDER_COLOR, &wrapper);
        }
        put_bytes(&mut message, FOLDERS, &folder);
    }
    let mut settings = Vec::new();
    put_bytes(&mut settings, GUILD_FOLDERS, &message);
    base64::engine::general_purpose::STANDARD.encode(settings)
}

pub(crate) fn fixed64s(value: Field<'_>) -> Vec<u64> {
    match value {
        Field::Fixed64(value) => vec![value],
        Field::Bytes(packed) => packed
            .chunks_exact(8)
            .map(|bytes| u64::from_le_bytes(bytes.try_into().expect("eight bytes")))
            .collect(),
        _ => Vec::new(),
    }
}

pub fn status_field(encoded: &str) -> Option<Vec<u8>> {
    let data = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()?;
    message(&data, STATUS).map(<[u8]>::to_vec)
}

pub fn encode_status(status: &[u8]) -> String {
    let mut settings = Vec::new();
    put_bytes(&mut settings, STATUS, status);
    base64::engine::general_purpose::STANDARD.encode(settings)
}

fn with_status_field(current: &[u8], number: u64, value: Option<&[u8]>, stale: &[u64]) -> Vec<u8> {
    let mut status = Vec::new();
    for (field, kept) in fields(current) {
        if field != number && !stale.contains(&field) {
            put_field(&mut status, field, &kept);
        }
    }
    if let Some(value) = value {
        put_bytes(&mut status, number, value);
    }
    status
}

pub fn write_custom(current: &[u8], custom: Option<&CustomStatus>, now_ms: u64) -> Vec<u8> {
    let message = custom.map(|custom| {
        let mut message = Vec::new();
        put_bytes(&mut message, CUSTOM_TEXT, custom.text.as_bytes());
        if let Some(id) = custom
            .emoji_id
            .as_deref()
            .and_then(|id| id.parse::<u64>().ok())
        {
            put_fixed64(&mut message, CUSTOM_EMOJI_ID, id);
        }
        if let Some(name) = &custom.emoji_name {
            put_bytes(&mut message, CUSTOM_EMOJI_NAME, name.as_bytes());
        }
        if let Some(at) = custom.expires_at_ms {
            put_fixed64(&mut message, CUSTOM_EXPIRES, at);
        }
        put_fixed64(&mut message, CUSTOM_CREATED, now_ms);
        message
    });
    with_status_field(current, STATUS_CUSTOM, message.as_deref(), &[])
}

pub fn write_status(current: &[u8], status: &str, now_ms: u64) -> Vec<u8> {
    let mut wrapper = Vec::new();
    put_bytes(&mut wrapper, 1, status.as_bytes());
    let created = fields(current).find_map(|(number, value)| match value {
        Field::Bytes(created) if number == STATUS_CREATED => Some(created.to_vec()),
        _ => None,
    });
    let same = status_of(current).as_deref() == Some(status);
    let created = match created.filter(|_| same) {
        Some(created) => created,
        None => {
            let mut created = Vec::new();
            put_varint(&mut created, 1 << 3 | VARINT);
            put_varint(&mut created, now_ms);
            created
        }
    };
    let status = with_status_field(
        current,
        STATUS_STATUS,
        Some(&wrapper),
        &[STATUS_EXPIRES, STATUS_CREATED],
    );
    with_status_field(&status, STATUS_CREATED, Some(&created), &[])
}

pub fn write_status_until(current: &[u8], status: &str, now_ms: u64, until_ms: u64) -> Vec<u8> {
    let mut written = write_status(current, status, now_ms);
    put_fixed64(&mut written, STATUS_EXPIRES, until_ms);
    written
}

fn status_of(status: &[u8]) -> Option<String> {
    fields(status).find_map(|(number, value)| match value {
        Field::Bytes(wrapper) if number == STATUS_STATUS => {
            fields(wrapper).find_map(|(number, value)| match value {
                Field::Bytes(text) if number == 1 => {
                    Some(String::from_utf8_lossy(text).into_owned())
                }
                _ => None,
            })
        }
        _ => None,
    })
}

pub fn write_show_game(current: &[u8], shown: bool) -> Vec<u8> {
    let mut wrapper = Vec::new();
    if shown {
        put_varint(&mut wrapper, 1 << 3 | VARINT);
        put_varint(&mut wrapper, 1);
    }
    with_status_field(current, STATUS_SHOW_GAME, Some(&wrapper), &[])
}

pub fn presence(status: &str, custom: Option<&CustomStatus>, now_ms: u64, away: Away) -> Value {
    let activities: Vec<Value> = custom
        .filter(|custom| !custom.is_empty() && !custom.expired(now_ms))
        .map(|custom| {
            let mut activity = json!({"type": 4, "name": "Custom Status"});
            if !custom.text.is_empty() {
                activity["state"] = json!(custom.text);
            }
            if custom.emoji_name.is_some() || custom.emoji_id.is_some() {
                activity["emoji"] = json!({
                    "name": custom.emoji_name,
                    "id": custom.emoji_id,
                    "animated": false,
                });
            }
            activity
        })
        .into_iter()
        .collect();
    let status = match away.idle_since {
        Some(_) if status == "online" => "idle",
        _ => status,
    };
    json!({
        "status": status,
        "since": away.idle_since.unwrap_or(0),
        "activities": activities,
        "afk": away.afk,
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Away {
    pub afk: bool,
    pub idle_since: Option<u64>,
}

const IDLE_AFTER_MS: u64 = 10 * 60 * 1000;
pub const AFK_TIMEOUT: u64 = 60;

impl Away {
    pub fn after(
        inactive_since: Option<u64>,
        afk_timeout: u64,
        show_idle: bool,
        now_ms: u64,
    ) -> (Self, Option<u64>) {
        let Some(since) = inactive_since else {
            return (Self::default(), None);
        };
        let afk_at = since + afk_timeout.saturating_mul(1000).min(IDLE_AFTER_MS);
        let idle_at = since + IDLE_AFTER_MS;
        let away = Self {
            afk: now_ms >= afk_at,
            idle_since: (show_idle && now_ms >= idle_at).then_some(since),
        };
        let next = [afk_at, idle_at]
            .into_iter()
            .filter(|&at| at > now_ms && (show_idle || at == afk_at))
            .min();
        (away, next)
    }
}

pub(crate) enum Field<'a> {
    Varint(u64),
    Fixed64(u64),
    Bytes(&'a [u8]),
    Fixed32(u32),
}

pub(crate) fn fields(mut data: &[u8]) -> impl Iterator<Item = (u64, Field<'_>)> {
    std::iter::from_fn(move || {
        let key = varint(&mut data)?;
        let value = match key & 7 {
            VARINT => Field::Varint(varint(&mut data)?),
            FIXED64 => {
                let (bytes, rest) = data.split_first_chunk::<8>()?;
                data = rest;
                Field::Fixed64(u64::from_le_bytes(*bytes))
            }
            BYTES => {
                let length = usize::try_from(varint(&mut data)?).ok()?;
                let bytes = data.get(..length)?;
                data = &data[length..];
                Field::Bytes(bytes)
            }
            FIXED32 => {
                let (bytes, rest) = data.split_first_chunk::<4>()?;
                data = rest;
                Field::Fixed32(u32::from_le_bytes(*bytes))
            }
            _ => return None,
        };
        Some((key >> 3, value))
    })
}

pub(crate) fn varint(data: &mut &[u8]) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let (&byte, rest) = data.split_first()?;
        *data = rest;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

pub(crate) fn put_varint(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

pub(crate) fn put_bytes(out: &mut Vec<u8>, number: u64, bytes: &[u8]) {
    put_varint(out, number << 3 | BYTES);
    put_varint(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

pub(crate) fn put_fixed64(out: &mut Vec<u8>, number: u64, value: u64) {
    put_varint(out, number << 3 | FIXED64);
    out.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn put_fixed32(out: &mut Vec<u8>, number: u64, value: u32) {
    put_varint(out, number << 3 | FIXED32);
    out.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn put_field(out: &mut Vec<u8>, number: u64, field: &Field<'_>) {
    match *field {
        Field::Varint(value) => {
            put_varint(out, number << 3 | VARINT);
            put_varint(out, value);
        }
        Field::Fixed64(value) => put_fixed64(out, number, value),
        Field::Bytes(bytes) => put_bytes(out, number, bytes),
        Field::Fixed32(value) => put_fixed32(out, number, value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_server_list_with_its_folders() {
        let folder = |id: &str, name: Option<&str>, color, servers: &[&str]| Folder {
            id: id.into(),
            name: name.map(Into::into),
            color,
            servers: servers.iter().map(|&id| id.into()).collect(),
        };
        let written = write_server_list(&[
            folder("", None, None, &["30"]),
            folder("7", Some("Games"), Some(0x5865f2), &["10", "40"]),
            folder("8", Some(" "), None, &["20"]),
        ]);
        let list = server_list(&written).unwrap();
        assert_eq!(list.order, ["30", "10", "40", "20"]);
        assert_eq!(
            list.folders,
            [
                folder("7", Some("Games"), Some(0x5865f2), &["10", "40"]),
                folder("8", None, None, &["20"]),
            ]
        );
        assert_eq!(server_list(&status_only("idle")), None);
    }

    fn status_only(status: &str) -> String {
        encode_status(&write_status(&[], status, 1))
    }

    #[test]
    fn a_status_set_for_a_while_says_when_it_ends() {
        let has = |status: &[u8], number: u64| fields(status).any(|(field, _)| field == number);
        let written = write_status_until(&[], "dnd", 1, 900_001);
        assert_eq!(status_of(&written).as_deref(), Some("dnd"));
        assert!(has(&written, STATUS_EXPIRES));
        let forever = write_status(&written, "dnd", 2);
        assert!(!has(&forever, STATUS_EXPIRES), "a later status drops the end");
    }

    fn custom_only(custom: Option<&CustomStatus>) -> String {
        encode_status(&write_custom(&[], custom, 1))
    }

    #[test]
    fn reads_and_writes_the_custom_status() {
        let status = CustomStatus {
            text: "Fixing the bridge".into(),
            emoji_name: Some("pog".into()),
            emoji_id: Some("1400000000000000300".into()),
            expires_at_ms: Some(1_791_300_000_000),
        };
        let written = custom_only(Some(&status));
        assert_eq!(
            read(&written),
            StatusSettings {
                status: None,
                custom: Some(Some(status)),
                afk_timeout: None,
                show_game: None,
                nsfw_commands_in_dms: None,
                stream_previews_disabled: None,
            }
        );
        assert_eq!(read(&custom_only(None)).custom, Some(None));
        assert_eq!(
            read(&status_only("idle")),
            StatusSettings {
                status: Some("idle".into()),
                custom: Some(None),
                afk_timeout: None,
                show_game: None,
                nsfw_commands_in_dms: None,
                stream_previews_disabled: None,
            },
            "the status comes whole: none in it is none"
        );
        let mut settings = Vec::new();
        put_bytes(&mut settings, 1, b"\x08\x01");
        put_varint(&mut settings, 6 << 3 | VARINT);
        put_varint(&mut settings, 300);
        let mut inner = Vec::new();
        let mut wrapper = Vec::new();
        put_bytes(&mut wrapper, 1, b"dnd");
        put_bytes(&mut inner, STATUS_STATUS, &wrapper);
        put_fixed64(&mut inner, 4, 9);
        put_bytes(&mut settings, STATUS, &inner);
        let read = read(&base64::engine::general_purpose::STANDARD.encode(settings));
        assert_eq!(read.status.as_deref(), Some("dnd"));
        assert_eq!(
            read.custom,
            Some(None),
            "a status without a custom status clears it, as another device's clearing does"
        );
        assert_eq!(super::read("not base64!"), StatusSettings::default());
    }

    #[test]
    fn reads_and_writes_whether_the_game_shows() {
        let game = |shown| encode_status(&write_show_game(&[], shown));
        assert_eq!(read(&game(false)).show_game, Some(false));
        assert_eq!(read(&game(true)).show_game, Some(true));
        assert_eq!(read(&status_only("idle")).show_game, None);
    }

    #[test]
    fn each_write_keeps_the_rest_of_the_status() {
        let custom = CustomStatus {
            text: "away for lunch".into(),
            ..CustomStatus::default()
        };
        let mut current = Vec::new();
        put_bytes(&mut current, STATUS_STATUS, b"\x0a\x03dnd");
        put_fixed64(&mut current, STATUS_EXPIRES, 9);
        put_bytes(&mut current, STATUS_CREATED, b"\x08\x05");
        put_bytes(&mut current, 9, b"kept");
        let has = |status: &[u8], number: u64| fields(status).any(|(field, _)| field == number);

        let written = write_custom(&current, Some(&custom), 100);
        let expected = StatusSettings {
            status: Some("dnd".into()),
            custom: Some(Some(custom)),
            afk_timeout: None,
            show_game: None,
            nsfw_commands_in_dms: None,
            stream_previews_disabled: None,
        };
        assert_eq!(read(&encode_status(&written)), expected);
        let data = base64::engine::general_purpose::STANDARD
            .decode(encode_status(&written))
            .unwrap();
        assert_eq!(
            fields(&data).map(|(number, _)| number).collect::<Vec<_>>(),
            [STATUS],
            "only the status goes, the rest stay as they are"
        );
        assert!(
            fields(&written)
                .any(|(number, value)| number == STATUS_EXPIRES
                    && matches!(value, Field::Fixed64(9))),
            "the status still ends when it would"
        );
        assert!(
            has(&written, 9),
            "unknown fields stay, as the client keeps them"
        );
        assert!(
            fields(message(&written, STATUS_CUSTOM).unwrap())
                .any(|(number, value)| number == CUSTOM_CREATED
                    && matches!(value, Field::Fixed64(100))),
            "a custom status says when it was set"
        );

        let written = write_show_game(&written, false);
        assert_eq!(
            read(&encode_status(&written)),
            StatusSettings {
                show_game: Some(false),
                ..expected.clone()
            }
        );

        let same = write_status(&written, "dnd", 200);
        assert_eq!(message(&same, STATUS_CREATED), Some(&b"\x08\x05"[..]));
        let written = write_status(&written, "idle", 200);
        assert_eq!(
            read(&encode_status(&written)),
            StatusSettings {
                status: Some("idle".into()),
                show_game: Some(false),
                ..expected
            }
        );
        assert!(
            !has(&written, STATUS_EXPIRES),
            "a new status stays until changed"
        );
        assert_eq!(
            message(&written, STATUS_CREATED),
            Some(&b"\x08\xc8\x01"[..]),
            "and says when it was set"
        );

        let cleared = write_custom(&written, None, 300);
        assert!(!has(&cleared, STATUS_CUSTOM));
        assert_eq!(read(&encode_status(&cleared)).custom, Some(None));
    }

    #[test]
    fn reads_whether_age_restricted_commands_are_offered_in_dms() {
        let encoded = |on: bool| {
            let mut wrapper = Vec::new();
            if on {
                put_varint(&mut wrapper, 1 << 3 | VARINT);
                put_varint(&mut wrapper, 1);
            }
            let mut text = Vec::new();
            put_bytes(&mut text, VIEW_NSFW_COMMANDS, &wrapper);
            let mut settings = Vec::new();
            put_bytes(&mut settings, TEXT_AND_IMAGES, &text);
            base64::engine::general_purpose::STANDARD.encode(settings)
        };
        assert_eq!(read(&encoded(true)).nsfw_commands_in_dms, Some(true));
        assert_eq!(read(&encoded(false)).nsfw_commands_in_dms, Some(false));
        assert_eq!(read(&status_only("idle")).nsfw_commands_in_dms, None);
    }

    #[test]
    fn reads_the_server_order_with_folders_in_place() {
        let packed = |ids: &[u64]| {
            ids.iter()
                .flat_map(|id| id.to_le_bytes())
                .collect::<Vec<_>>()
        };
        let mut folders = Vec::new();
        let mut folder = Vec::new();
        put_bytes(&mut folder, FOLDER_GUILDS, &packed(&[30]));
        put_bytes(&mut folders, FOLDERS, &folder);
        let mut folder = Vec::new();
        put_bytes(&mut folder, FOLDER_GUILDS, &packed(&[10, 20]));
        put_bytes(&mut folder, 3, b"\x0a\x05Games");
        put_bytes(&mut folders, FOLDERS, &folder);
        let mut folder = Vec::new();
        put_fixed64(&mut folder, FOLDER_GUILDS, 5);
        put_bytes(&mut folders, FOLDERS, &folder);
        put_bytes(&mut folders, GUILD_POSITIONS, &packed(&[1, 2]));
        let mut settings = Vec::new();
        put_bytes(&mut settings, STATUS, b"");
        put_bytes(&mut settings, GUILD_FOLDERS, &folders);
        let encoded = base64::engine::general_purpose::STANDARD.encode(&settings);
        assert_eq!(
            server_list(&encoded).unwrap().order,
            ["30", "10", "20", "5"]
        );

        let mut folders = Vec::new();
        put_bytes(&mut folders, GUILD_POSITIONS, &packed(&[2, 1]));
        let mut settings = Vec::new();
        put_bytes(&mut settings, GUILD_FOLDERS, &folders);
        let encoded = base64::engine::general_purpose::STANDARD.encode(&settings);
        assert_eq!(server_list(&encoded).unwrap().order, ["2", "1"]);
        assert_eq!(server_list(&custom_only(None)), None);
    }

    #[test]
    fn presence_carries_the_custom_status_until_it_ends() {
        let status = CustomStatus {
            text: "Away".into(),
            emoji_name: Some("🌙".into()),
            emoji_id: None,
            expires_at_ms: Some(2_000),
        };
        let shown = presence("idle", Some(&status), 1_000, Away::default());
        assert_eq!(shown["status"], "idle");
        assert_eq!(
            shown["activities"],
            json!([{"type": 4, "name": "Custom Status", "state": "Away",
                "emoji": {"name": "🌙", "id": null, "animated": false}}])
        );
        assert_eq!(
            presence("online", Some(&status), 2_000, Away::default())["activities"],
            json!([])
        );
    }

    #[test]
    fn a_session_nobody_uses_goes_afk_then_idle_as_the_web_client_does() {
        const MINUTE: u64 = 60_000;
        let since = 1_000_000;
        let at = |minutes: u64, show_idle| {
            Away::after(Some(since), 60, show_idle, since + minutes * MINUTE)
        };
        assert_eq!(Away::after(None, 60, true, since), (Away::default(), None));
        assert_eq!(at(0, true), (Away::default(), Some(since + MINUTE)));
        let afk = Away {
            afk: true,
            idle_since: None,
        };
        assert_eq!(at(1, true), (afk, Some(since + 10 * MINUTE)));
        let idle = Away {
            afk: true,
            idle_since: Some(since),
        };
        assert_eq!(at(10, true), (idle, None));
        assert_eq!(at(10, false), (afk, None), "never idle when that's off");
        assert_eq!(
            Away::after(Some(since), 3600, true, since + 10 * MINUTE).0,
            idle
        );

        let shown = presence("online", None, 0, idle);
        assert_eq!(
            (&shown["status"], &shown["since"], &shown["afk"]),
            (&json!("idle"), &json!(since), &json!(true))
        );
        let shown = presence("online", None, 0, afk);
        assert_eq!(
            (&shown["status"], &shown["since"]),
            (&json!("online"), &json!(0))
        );
        assert_eq!(presence("dnd", None, 0, idle)["status"], "dnd");
    }

    #[test]
    fn writes_the_stream_previews_keeping_the_rest_of_the_voice_settings() {
        let mut wrapper = Vec::new();
        wrapper.extend([1 << 3, 0xac, 0x02]);
        let mut voice = Vec::new();
        put_bytes(&mut voice, VOICE_AFK_TIMEOUT, &wrapper);
        let mut settings = Vec::new();
        put_bytes(&mut settings, VOICE_AND_VIDEO, &voice);
        let current = base64::engine::general_purpose::STANDARD.encode(settings);
        assert_eq!(read(&current).stream_previews_disabled, Some(false));
        let off = write_stream_previews(&current, true);
        let read_off = read(&off);
        assert_eq!(read_off.stream_previews_disabled, Some(true));
        assert_eq!(read_off.afk_timeout, Some(300));
        let on = write_stream_previews(&off, false);
        assert_eq!(read(&on).stream_previews_disabled, Some(false));
        assert_eq!(read(&on).afk_timeout, Some(300));
    }

    #[test]
    fn reads_the_afk_timeout() {
        let mut wrapper = Vec::new();
        wrapper.extend([1 << 3, 0xac, 0x02]);
        let mut voice = Vec::new();
        put_bytes(&mut voice, VOICE_AFK_TIMEOUT, &wrapper);
        let mut settings = Vec::new();
        put_bytes(&mut settings, VOICE_AND_VIDEO, &voice);
        let encoded = base64::engine::general_purpose::STANDARD.encode(settings);
        assert_eq!(read(&encoded).afk_timeout, Some(300));
        assert_eq!(read(&status_only("dnd")).afk_timeout, None);
    }
}
