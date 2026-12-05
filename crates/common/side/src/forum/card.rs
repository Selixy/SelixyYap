use selixyyap_core::{
    application::{ForumInfo, ForumPost},
    chat::ShownEmoji,
    i18n::tr,
};

pub const SHOWN_TAGS: usize = 3;

pub struct Card {
    pub room: String,
    pub heading: Option<&'static str>,
    pub name: String,
    pub pinned: bool,
    pub new: bool,
    pub unread: bool,
    pub tags: Vec<(String, Option<ShownEmoji>)>,
    pub more_tags: usize,
    pub person: Option<(String, Option<u32>)>,
    pub text: String,
    pub reaction: Option<(ShownEmoji, String)>,
    pub replies: u64,
    pub time: String,
    pub picture: Option<(String, bool)>,
}

pub fn card(
    post: &ForumPost,
    info: &ForumInfo,
    now: u64,
    ago: impl Fn(u64, u64) -> String,
) -> Card {
    let thread = &post.thread;
    let starter = post.starter.as_ref();
    let first = starter.and_then(Option::as_ref);
    let (person, words) = match starter {
        Some(Some(first)) => (Some(&first.author), first.text.as_str()),
        Some(None) => (None, tr("forum.original_message_was_deleted")),
        None => (None, ""),
    };
    let reaction = match first.and_then(|first| first.reaction.as_ref()) {
        Some((emoji, count)) => Some((emoji.clone(), count.to_string())),
        None if first.is_some() => info.reaction.clone().map(|emoji| (emoji, String::new())),
        None => None,
    };
    let at = if info.by_creation {
        thread.created_ms
    } else {
        thread.active_ms
    };
    Card {
        room: thread.room.clone(),
        heading: None,
        name: thread.name.clone(),
        pinned: thread.pinned,
        new: post.new,
        unread: thread.unread,
        tags: post
            .tags
            .iter()
            .take(SHOWN_TAGS)
            .map(|tag| (tag.name.clone(), tag.emoji.clone()))
            .collect(),
        more_tags: post.tags.len().saturating_sub(SHOWN_TAGS),
        person: person.map(|person| (person.name.clone(), person.color)),
        text: words.to_owned(),
        reaction,
        replies: thread.replies,
        time: ago(at, now),
        picture: first.and_then(|first| first.picture.clone().map(|url| (url, first.spoiler))),
    }
}

pub fn pictures(cards: &[Card]) -> Vec<&str> {
    let mut urls = Vec::new();
    for card in cards {
        urls.extend(
            card.picture
                .as_ref()
                .filter(|(_, spoiler)| !spoiler)
                .map(|(url, _)| url.as_str()),
        );
        let emoji = card.tags.iter().filter_map(|(_, emoji)| emoji.as_ref());
        for emoji in emoji.chain(card.reaction.as_ref().map(|(emoji, _)| emoji)) {
            urls.extend(emoji.picture.as_deref());
        }
    }
    urls
}
