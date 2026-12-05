use std::collections::HashMap;

use selixyyap_core::{chat::CustomEmoji, emoji as names, i18n::tr};

use crate::{Category, EmojiLists, EmojiMark, Face};

pub(super) struct Group {
    pub heading: Option<(String, EmojiMark)>,
    pub cells: Vec<(Face, bool)>,
}

fn found(lists: &EmojiLists, catalog: &'static [Category]) -> Vec<(Face, bool)> {
    let query = lists.query.as_str();
    let mut cells: Vec<(Face, bool)> = lists
        .sets
        .iter()
        .flat_map(|set| &set.emoji)
        .filter(|emoji| emoji.text.to_lowercase().contains(query))
        .map(|emoji| (Face::Custom(emoji.clone()), emoji.usable))
        .collect();
    cells.extend(
        catalog
            .iter()
            .flat_map(|category| category.emoji.iter().copied())
            .filter(|key| emojis::get(key).is_some_and(|emoji| names::matches(emoji, query)))
            .map(|key| (Face::Unicode(key), true)),
    );
    cells
}

fn used(lists: &EmojiLists) -> [Group; 2] {
    let custom: HashMap<&str, &CustomEmoji> = lists
        .sets
        .iter()
        .flat_map(|set| &set.emoji)
        .map(|emoji| (emoji.id.as_str(), emoji))
        .collect();
    let face = |key: &str| match key.rsplit_once(':') {
        Some((_, id)) => custom.get(id).map(|emoji| Face::Custom((*emoji).clone())),
        None => emojis::get(key).map(|emoji| Face::Unicode(emoji.as_str())),
    };
    let group = |name: &'static str, mark: EmojiMark, list: &[(String, bool)]| Group {
        heading: Some((tr(name).into(), mark)),
        cells: list
            .iter()
            .filter_map(|(key, usable)| Some((face(key)?, *usable)))
            .collect(),
    };
    [
        group("common.favorites", EmojiMark::Star, &lists.favorites),
        group(
            "picker.emoji.frequently_used",
            EmojiMark::Clock,
            &lists.frequent,
        ),
    ]
}

fn servers(lists: &EmojiLists) -> impl Iterator<Item = Group> {
    lists.sets.iter().filter_map(|set| {
        let first = set.emoji.first()?;
        let mark = match &set.icon {
            Some(url) => EmojiMark::Icon(url.clone()),
            None => EmojiMark::Face(Face::Custom(first.clone())),
        };
        Some(Group {
            heading: Some((set.server.clone(), mark)),
            cells: set
                .emoji
                .iter()
                .map(|emoji| (Face::Custom(emoji.clone()), emoji.usable))
                .collect(),
        })
    })
}

fn categories(catalog: &'static [Category]) -> impl Iterator<Item = Group> {
    catalog.iter().map(|category| Group {
        heading: Some((
            tr(category.name).into(),
            EmojiMark::Face(Face::Unicode(category.icon)),
        )),
        cells: category
            .emoji
            .iter()
            .map(|key| (Face::Unicode(key), true))
            .collect(),
    })
}

pub(super) fn groups(lists: &EmojiLists, catalog: &'static [Category]) -> Vec<Group> {
    if !lists.query.is_empty() {
        return vec![Group {
            heading: None,
            cells: found(lists, catalog),
        }];
    }
    used(lists)
        .into_iter()
        .chain(servers(lists))
        .chain(categories(catalog))
        .collect()
}
