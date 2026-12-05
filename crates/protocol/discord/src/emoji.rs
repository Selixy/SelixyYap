use std::collections::HashMap;

use selixyyap_model::chat::{CustomEmoji, EmojiSet};
use selixyyap_i18n::i18n::later;

pub mod names;

pub const NEWEST: emojis::UnicodeVersion = emojis::UnicodeVersion::new(15, 0);

pub fn custom_key(emoji: &CustomEmoji) -> String {
    format!("{}:{}", emoji.text.trim_matches(':'), emoji.id)
}

pub fn composer_text(key: &str) -> String {
    match key.split_once(':') {
        Some((name, _)) => format!(":{name}:"),
        None => key.to_owned(),
    }
}

pub fn shortcode_title(key: &str) -> String {
    match emojis::get(key).and_then(emojis::Emoji::shortcode) {
        Some(code) => format!(":{code}:"),
        None => title(key),
    }
}

pub fn title(key: &str) -> String {
    if let Some((name, id)) = key.split_once(':')
        && !name.is_empty()
        && id.bytes().all(|byte| byte.is_ascii_digit())
    {
        return format!(":{name}:");
    }
    let name = emojis::get(key).map_or(key, emojis::Emoji::name);
    let mut chars = name.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

pub fn shortcode(key: &str) -> String {
    if key.starts_with(':') && key.ends_with(':') && key.len() > 2 {
        return key.to_owned();
    }
    let codes = || {
        emojis::get(key)
            .into_iter()
            .flat_map(emojis::Emoji::shortcodes)
    };
    codes()
        .find(|code| code.starts_with(|c: char| c.is_ascii_alphanumeric()))
        .or_else(|| codes().next())
        .map_or_else(|| key.to_owned(), |code| format!(":{code}:"))
}

const MIN_QUERY: usize = 2;
const MAX_QUERY: usize = 32;

pub fn query(text: &str, cursor: usize) -> Option<(usize, &str)> {
    let before = text.get(..cursor)?;
    let colon = before.rfind(':')?;
    let query = &before[colon + 1..];
    let starts_word = before[..colon]
        .chars()
        .next_back()
        .is_none_or(|previous| previous.is_whitespace() || "([{\"'".contains(previous));
    let name = |c: char| c.is_ascii_alphanumeric() || "_+-".contains(c);
    (starts_word && (MIN_QUERY..=MAX_QUERY).contains(&query.len()) && query.chars().all(name))
        .then_some((colon, query))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub key: String,
    pub name: String,
}

pub fn suggestions(
    query: &str,
    custom: &[EmojiSet],
    drawn: impl Fn(&str) -> bool,
    limit: usize,
) -> Vec<Found> {
    let query = query.to_lowercase();
    let rank = |name: &str| {
        let lower = name.to_lowercase();
        if lower == query {
            Some(0)
        } else if lower.starts_with(&query) {
            Some(1)
        } else if lower.contains(&query) {
            Some(2)
        } else {
            None
        }
    };
    let mut found: Vec<(u8, bool, String, String)> = Vec::new();
    for emoji in custom.iter().flat_map(|set| &set.emoji) {
        let name = emoji.text.trim_matches(':');
        if let Some(rank) = rank(name) {
            found.push((rank, false, name.to_owned(), custom_key(emoji)));
        }
    }
    for emoji in emojis::iter().filter(|emoji| offered(emoji, &drawn)) {
        if let Some((rank, code)) = emoji
            .shortcodes()
            .filter_map(|code| Some((rank(code)?, code)))
            .min_by_key(|(rank, _)| *rank)
        {
            found.push((rank, true, code.to_owned(), emoji.as_str().to_owned()));
        }
    }
    found.sort_by_key(|(rank, unicode, ..)| (*rank, *unicode));
    found
        .into_iter()
        .take(limit)
        .map(|(_, _, name, key)| Found {
            key,
            name: format!(":{name}:"),
        })
        .collect()
}

pub fn offered(emoji: &emojis::Emoji, drawn: impl Fn(&str) -> bool) -> bool {
    emoji.unicode_version() <= NEWEST && drawn(emoji.as_str())
}

pub fn discord_key(name: &str, custom: &HashMap<&str, &CustomEmoji>) -> Option<(String, bool)> {
    if let Some(emoji) = custom.get(name) {
        return Some((custom_key(emoji), emoji.usable));
    }
    let (base, tone) = match name.split_once("_tone") {
        Some((start, rest)) if !rest.contains("_tone") => {
            let (tone, end) = rest.split_at_checked(1)?;
            (format!("{start}{end}"), tone)
        }
        _ => (name.to_owned(), ""),
    };
    let names = names::NAMES;
    let emoji = names
        .binary_search_by_key(&base.as_str(), |(name, _)| name)
        .ok()
        .and_then(|at| emojis::get(names[at].1))
        .or_else(|| country_flag(&base))
        .or_else(|| emojis::get_by_shortcode(&base))?;
    let emoji = match tone {
        "" => emoji,
        "1" => emoji.with_skin_tone(emojis::SkinTone::Light)?,
        "2" => emoji.with_skin_tone(emojis::SkinTone::MediumLight)?,
        "3" => emoji.with_skin_tone(emojis::SkinTone::Medium)?,
        "4" => emoji.with_skin_tone(emojis::SkinTone::MediumDark)?,
        "5" => emoji.with_skin_tone(emojis::SkinTone::Dark)?,
        _ => return None,
    };
    (emoji.unicode_version() <= NEWEST).then(|| (emoji.as_str().to_owned(), true))
}

pub fn discord_name(key: &str) -> Option<String> {
    if let Some((_, id)) = key.rsplit_once(':') {
        return Some(id.to_owned());
    }
    let emoji = emojis::get(key)?;
    let base = emoji
        .with_skin_tone(emojis::SkinTone::Default)
        .unwrap_or(emoji);
    let flag = || {
        let letters: Option<String> = base
            .as_str()
            .chars()
            .map(|point| {
                let letter = u32::from(point).checked_sub(0x1F1E6)?;
                (letter < 26).then(|| char::from(b'a' + letter as u8))
            })
            .collect();
        letters
            .filter(|letters| letters.len() == 2)
            .map(|letters| format!("flag_{letters}"))
    };
    let none = HashMap::new();
    let plain = |text: &str| text.replace('\u{FE0F}', "");
    let first = names::FIRST
        .iter()
        .find(|(glyph, _)| plain(glyph) == plain(base.as_str()))
        .map(|(_, name)| (*name).to_owned());
    first
        .into_iter()
        .chain(
            base.shortcodes()
                .filter(|code| code.starts_with(|c: char| c.is_ascii_alphanumeric()))
                .map(str::to_owned),
        )
        .chain(
            names::NAMES
                .iter()
                .filter(|(_, glyph)| {
                    emojis::get(glyph).map(emojis::Emoji::as_str) == Some(base.as_str())
                })
                .map(|(name, _)| (*name).to_owned()),
        )
        .chain(flag())
        .chain(base.shortcodes().map(str::to_owned))
        .find(|name| discord_key(name, &none).is_some_and(|(found, _)| found == base.as_str()))
}

fn country_flag(name: &str) -> Option<&'static emojis::Emoji> {
    let code = name.strip_prefix("flag_").filter(|code| code.len() == 2)?;
    let flag: String = code
        .bytes()
        .map(|letter| char::from_u32(0x1F1E6 + u32::from(letter.checked_sub(b'a')?)))
        .collect::<Option<_>>()?;
    emojis::get(&flag)
}

pub fn discord_keys<'a>(
    names: impl IntoIterator<Item = &'a String>,
    custom: &HashMap<&str, &CustomEmoji>,
) -> Vec<(String, bool)> {
    names
        .into_iter()
        .filter_map(|name| discord_key(name, custom))
        .collect()
}

pub fn category(group: emojis::Group) -> (&'static str, &'static str) {
    match group {
        emojis::Group::SmileysAndEmotion => ("😀", later("emoji.smileys_emotion")),
        emojis::Group::PeopleAndBody => ("👋", later("emoji.people_body")),
        emojis::Group::AnimalsAndNature => ("🐻", later("emoji.animals_nature")),
        emojis::Group::FoodAndDrink => ("🍔", later("emoji.food_drink")),
        emojis::Group::TravelAndPlaces => ("✈️", later("emoji.travel_places")),
        emojis::Group::Activities => ("⚽", later("emoji.activities")),
        emojis::Group::Objects => ("💡", later("emoji.objects")),
        emojis::Group::Symbols => ("🔣", later("emoji.symbols")),
        emojis::Group::Flags => ("🏁", later("emoji.flags")),
    }
}

pub fn matches(emoji: &emojis::Emoji, query: &str) -> bool {
    emoji.name().contains(query) || emoji.shortcodes().any(|code| code.contains(query))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn custom(text: &str, id: &str, usable: bool) -> CustomEmoji {
        CustomEmoji {
            text: text.into(),
            id: id.into(),
            animated: false,
            usable,
            picture: String::new(),
        }
    }

    #[test]
    fn finds_emoji_by_discord_names() {
        assert!(
            names::NAMES.windows(2).all(|pair| pair[0].0 < pair[1].0),
            "sorted"
        );
        let talk = custom(":talk:", "5", false);
        let custom = HashMap::from([("5", &talk)]);
        let key = |name| discord_key(name, &custom).map(|(key, _)| key);
        assert_eq!(key("skull_crossbones").as_deref(), Some("☠️"));
        assert_eq!(key("slight_smile").as_deref(), Some("🙂"));
        assert_eq!(key("joy").as_deref(), Some("😂"));
        assert_eq!(key("thumbsup_tone4").as_deref(), Some("👍🏾"));
        assert_eq!(key("person_tone1_bald").as_deref(), Some("🧑🏻‍🦲"));
        assert_eq!(key("6"), None, "a custom emoji not usable here");
        assert_eq!(key("no_such_emoji"), None);
        assert_eq!(discord_key("5", &custom), Some(("talk:5".into(), false)));
        assert_eq!(key("100").as_deref(), Some("💯"));
        assert_eq!(key("1234").as_deref(), Some("🔢"));
        assert_eq!(key("flag_fr").as_deref(), Some("🇫🇷"));
        assert_eq!(key("flag_cl").as_deref(), Some("🇨🇱"));
        assert_eq!(key("flag_tv").as_deref(), Some("🇹🇻"));
        assert_eq!(key("beach_umbrella").as_deref(), Some("⛱️"));
        assert_eq!(key("city_sunset").as_deref(), Some("🌇"));
    }

    #[test]
    fn names_an_emoji_as_discord_keeps_its_favourites() {
        for (key, name) in [
            ("☠️", "skull_crossbones"),
            ("🙂", "slight_smile"),
            ("😂", "joy"),
            ("🇫🇷", "flag_fr"),
            ("🇨🇱", "flag_cl"),
            ("💯", "100"),
            ("⛱️", "beach_umbrella"),
            ("talk:5", "5"),
        ] {
            assert_eq!(discord_name(key).as_deref(), Some(name), "{key}");
        }
        assert_eq!(discord_name("👍").as_deref(), Some("thumbsup"));
        assert_eq!(discord_name("📧").as_deref(), Some("e_mail"));
        assert_eq!(discord_name("👍🏾").as_deref(), Some("thumbsup"));
        assert_eq!(discord_name("not an emoji"), None);
    }

    #[test]
    fn suggests_emoji_for_the_name_being_typed() {
        assert_eq!(query("look :thu", 9), Some((5, "thu")));
        assert_eq!(query(":+1", 3), Some((0, "+1")));
        assert_eq!(query("(:pizza", 7), Some((1, "pizza")));
        assert_eq!(query("look :t", 7), None, "two letters at least");
        assert_eq!(query("at 10:30", 8), None, "not after a letter or digit");
        assert_eq!(query(":thumbs up", 10), None, "a space ends it");
        assert_eq!(query(":pog:", 5), None, "a closed name");

        let custom = [EmojiSet {
            id: "90".into(),
            server: "Games".into(),
            icon: None,
            emoji: vec![custom(":thunk:", "5", true)],
        }];
        let all = |_: &str| true;
        let found = suggestions("thu", &custom, all, 10);
        assert_eq!(found[0].key, "thunk:5", "a server's emoji first");
        assert_eq!(found[0].name, ":thunk:");
        assert!(
            found[1..]
                .iter()
                .any(|found| found.key == "👍" && found.name == ":thumbsup:")
        );
        assert!(found.len() <= 10);
        let exact = suggestions("pizza", &[], all, 10);
        assert_eq!(
            (exact[0].key.as_str(), exact[0].name.as_str()),
            ("🍕", ":pizza:")
        );
        assert!(suggestions("zzzzzz", &[], all, 10).is_empty());
        assert!(
            suggestions("pizza", &[], |_| false, 10).is_empty(),
            "only what the client draws"
        );
    }

    #[test]
    fn names_emoji_as_the_pickers_show_them() {
        assert_eq!(title("👍"), "Thumbs up");
        assert_eq!(title("talk:5"), ":talk:");
        assert_eq!(composer_text("talk:5"), ":talk:");
        assert_eq!(shortcode("👍"), ":thumbsup:");
    }
}
