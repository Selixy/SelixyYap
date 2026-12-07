use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_gpui_kit::{Twemoji, metrics};

const REGIONS: [(&str, &str); 31] = [
    ("en-US", "US"),
    ("en-GB", "GB"),
    ("bg", "BG"),
    ("zh-CN", "CN"),
    ("zh-TW", "TW"),
    ("hr", "HR"),
    ("cs", "CZ"),
    ("da", "DK"),
    ("nl", "NL"),
    ("fi", "FI"),
    ("fr", "FR"),
    ("de", "DE"),
    ("el", "GR"),
    ("hi", "IN"),
    ("hu", "HU"),
    ("id", "ID"),
    ("it", "IT"),
    ("ja", "JP"),
    ("ko", "KR"),
    ("lt", "LT"),
    ("no", "NO"),
    ("pl", "PL"),
    ("pt-BR", "BR"),
    ("ro", "RO"),
    ("ru", "RU"),
    ("es-ES", "ES"),
    ("sv-SE", "SE"),
    ("th", "TH"),
    ("tr", "TR"),
    ("uk", "UA"),
    ("vi", "VN"),
];

const REGIONAL_A: u32 = 0x1f1e6;

pub(super) fn flag(code: &str) -> Option<String> {
    let (_, region) = REGIONS.iter().find(|(known, _)| *known == code)?;
    region
        .bytes()
        .map(|letter| char::from_u32(REGIONAL_A + u32::from(letter - b'A')))
        .collect()
}

pub(super) fn flag_room(emoji: String) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .justify_center()
        .w(px(metrics::LANGUAGE_FLAG_ROOM))
        .ml(px(-metrics::SPACE_XS))
        .mr(px(-metrics::SPACE_XXS))
        .child(Twemoji::new(emoji, metrics::LANGUAGE_FLAG))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::flag;

    #[test]
    fn a_language_shows_the_flag_of_its_country() {
        assert_eq!(flag("fr").as_deref(), Some("\u{1f1eb}\u{1f1f7}"));
        assert_eq!(flag("uk").as_deref(), Some("\u{1f1fa}\u{1f1e6}"));
        assert_eq!(flag("es-419"), None);
    }
}
