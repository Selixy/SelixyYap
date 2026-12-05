use std::sync::OnceLock;

use selixyyap_core::emoji as names;

pub struct Category {
    pub icon: &'static str,
    pub name: &'static str,
    pub emoji: Vec<&'static str>,
}

pub fn catalog(mut draws: impl FnMut(&str) -> bool) -> &'static [Category] {
    static CATALOG: OnceLock<Vec<Category>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        emojis::Group::iter()
            .map(|group| {
                let (icon, name) = names::category(group);
                let emoji = group
                    .emojis()
                    .filter(|emoji| {
                        emoji.unicode_version() <= names::NEWEST && draws(emoji.as_str())
                    })
                    .map(emojis::Emoji::as_str)
                    .collect();
                Category { icon, name, emoji }
            })
            .collect()
    })
}
