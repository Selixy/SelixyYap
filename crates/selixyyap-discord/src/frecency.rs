use base64::Engine;

use crate::settings::{Field, fields, varint};

const FAVORITE_EMOJIS: u64 = 5;
const EMOJI_FRECENCY: u64 = 6;
const GUILD_AND_CHANNEL_FRECENCY: u64 = 12;
const EMOJI_REACTION_FRECENCY: u64 = 13;
const GUILD_AND_CHANNELS: u64 = 1;
const EMOJIS: u64 = 1;
const KEY: u64 = 1;
const VALUE: u64 = 2;
const TOTAL_USES: u64 = 1;
const RECENT_USES: u64 = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Uses {
    pub total: u32,
    pub recent: Vec<u64>,
}

pub fn read_places(encoded: &str) -> Option<Vec<(String, Uses)>> {
    let data = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()?;
    let places = fields(&data).find_map(|(number, value)| match value {
        Field::Bytes(bytes) if number == GUILD_AND_CHANNEL_FRECENCY => Some(bytes),
        _ => None,
    })?;
    let mut read = Vec::new();
    for (number, value) in fields(places) {
        let (GUILD_AND_CHANNELS, Field::Bytes(entry)) = (number, value) else {
            continue;
        };
        let mut id = None;
        let mut uses = Uses::default();
        for (number, value) in fields(entry) {
            match (number, value) {
                (KEY, Field::Fixed64(key)) => id = Some(key),
                (VALUE, Field::Bytes(item)) => uses = read_uses(item),
                _ => {}
            }
        }
        if let Some(id) = id {
            read.push((id.to_string(), uses));
        }
    }
    Some(read)
}

fn read_uses(item: &[u8]) -> Uses {
    let mut uses = Uses::default();
    for (number, value) in fields(item) {
        match (number, value) {
            (TOTAL_USES, Field::Varint(total)) => uses.total = total as u32,
            (RECENT_USES, Field::Varint(at)) => uses.recent.push(at),
            (RECENT_USES, Field::Bytes(mut packed)) => {
                while let Some(at) = varint(&mut packed) {
                    uses.recent.push(at);
                }
            }
            _ => {}
        }
    }
    uses.recent.retain(|at| *at > 0);
    uses.recent.sort_unstable();
    uses
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Emojis {
    pub favorites: Option<Vec<String>>,
    pub used: Option<Vec<(String, Uses)>>,
    pub reactions: Option<Vec<(String, Uses)>>,
}

fn read_emoji_uses(frecency: &[u8]) -> Vec<(String, Uses)> {
    let mut read = Vec::new();
    for (number, value) in fields(frecency) {
        let (EMOJIS, Field::Bytes(entry)) = (number, value) else {
            continue;
        };
        let mut name = None;
        let mut uses = Uses::default();
        for (number, value) in fields(entry) {
            match (number, value) {
                (KEY, Field::Bytes(key)) => name = String::from_utf8(key.to_vec()).ok(),
                (VALUE, Field::Bytes(item)) => uses = read_uses(item),
                _ => {}
            }
        }
        if let Some(name) = name.filter(|name| !name.is_empty()) {
            read.push((name, uses));
        }
    }
    read
}

pub fn read_emojis(encoded: &str) -> Option<Emojis> {
    let data = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()?;
    let mut emojis = Emojis::default();
    for (number, value) in fields(&data) {
        let Field::Bytes(bytes) = value else { continue };
        match number {
            FAVORITE_EMOJIS => {
                emojis.favorites = Some(
                    fields(bytes)
                        .filter_map(|(number, value)| match value {
                            Field::Bytes(name) if number == EMOJIS => {
                                String::from_utf8(name.to_vec()).ok()
                            }
                            _ => None,
                        })
                        .collect(),
                );
            }
            EMOJI_FRECENCY => emojis.used = Some(read_emoji_uses(bytes)),
            EMOJI_REACTION_FRECENCY => emojis.reactions = Some(read_emoji_uses(bytes)),
            _ => {}
        }
    }
    (emojis != Emojis::default()).then_some(emojis)
}

pub const MOST_FAVORITE_EMOJIS: usize = 250;

pub fn write_favorite_emojis(favorites: &[String]) -> String {
    let mut message = Vec::new();
    for name in favorites {
        crate::settings::put_bytes(&mut message, EMOJIS, name.as_bytes());
    }
    let mut settings = Vec::new();
    crate::settings::put_bytes(&mut settings, FAVORITE_EMOJIS, &message);
    base64::engine::general_purpose::STANDARD.encode(settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::put_bytes;

    #[test]
    fn writes_the_favourite_emoji_as_it_reads_them() {
        let favorites = vec![
            "1400000000000000300".to_owned(),
            "skull_crossbones".to_owned(),
        ];
        let read = read_emojis(&write_favorite_emojis(&favorites)).expect("they read back");
        assert_eq!(read.favorites, Some(favorites));
        assert_eq!((read.used, read.reactions), (None, None));
        let none = base64::engine::general_purpose::STANDARD
            .decode(write_favorite_emojis(&[]))
            .unwrap();
        assert_eq!(none, [(FAVORITE_EMOJIS << 3 | 2) as u8, 0]);
    }

    #[test]
    fn reads_the_places_used_and_when() {
        let mut item = vec![(TOTAL_USES << 3) as u8, 7];
        let mut packed = Vec::new();
        for at in [1_700_000_000_000u64, 1_600_000_000_000, 0] {
            crate::settings::put_varint(&mut packed, at);
        }
        put_bytes(&mut item, RECENT_USES, &packed);
        let mut entry = vec![(KEY << 3 | 1) as u8];
        entry.extend(81_384_788_765_712_384u64.to_le_bytes());
        put_bytes(&mut entry, VALUE, &item);
        let mut map = Vec::new();
        put_bytes(&mut map, GUILD_AND_CHANNELS, &entry);
        let mut settings = Vec::new();
        put_bytes(&mut settings, GUILD_AND_CHANNEL_FRECENCY, &map);
        let encoded = base64::engine::general_purpose::STANDARD.encode(settings);
        assert_eq!(
            read_places(&encoded),
            Some(vec![(
                "81384788765712384".into(),
                Uses {
                    total: 7,
                    recent: vec![1_600_000_000_000, 1_700_000_000_000],
                }
            )])
        );
        assert_eq!(read_places(""), None, "an update without them");
    }

    #[test]
    fn reads_the_favourite_and_used_emoji() {
        let mut favorites = Vec::new();
        put_bytes(&mut favorites, EMOJIS, b"skull_crossbones");
        put_bytes(&mut favorites, EMOJIS, b"1234567890");
        let mut item = vec![(TOTAL_USES << 3) as u8, 3];
        let mut packed = Vec::new();
        crate::settings::put_varint(&mut packed, 1_700_000_000_000);
        put_bytes(&mut item, RECENT_USES, &packed);
        let mut entry = Vec::new();
        put_bytes(&mut entry, KEY, b"joy");
        put_bytes(&mut entry, VALUE, &item);
        let mut used = Vec::new();
        put_bytes(&mut used, EMOJIS, &entry);
        let mut settings = Vec::new();
        put_bytes(&mut settings, FAVORITE_EMOJIS, &favorites);
        put_bytes(&mut settings, EMOJI_FRECENCY, &used);
        put_bytes(&mut settings, EMOJI_REACTION_FRECENCY, &used);
        let encoded = base64::engine::general_purpose::STANDARD.encode(settings);
        let joy = vec![(
            "joy".to_owned(),
            Uses {
                total: 3,
                recent: vec![1_700_000_000_000],
            },
        )];
        assert_eq!(
            read_emojis(&encoded),
            Some(Emojis {
                favorites: Some(vec!["skull_crossbones".into(), "1234567890".into()]),
                used: Some(joy.clone()),
                reactions: Some(joy),
            })
        );
        assert_eq!(read_emojis(""), None, "an update without them");
        let mut only = Vec::new();
        put_bytes(&mut only, FAVORITE_EMOJIS, &favorites);
        let only = base64::engine::general_purpose::STANDARD.encode(only);
        assert_eq!(read_emojis(&only).unwrap().used, None);
    }
}
