use selixyyap_core::{
    application::{ForumInfo, ForumPosts, ForumView},
    i18n::tr,
};

use super::{Card, card};

pub fn forum_note(forum: &ForumView, posts: &ForumPosts) -> (Option<String>, bool) {
    let cards = posts.active.len() + posts.older.len();
    match &posts.found {
        Some(None) => (Some(tr("common.searching").to_owned()), false),
        Some(Some(Err(error))) => (Some(error.clone()), false),
        Some(Some(Ok(found))) => (None, found.is_empty()),
        None if cards == 0 && forum.list.loading => (Some(tr("forum.loading_posts").into()), false),
        None if cards == 0 => (forum.list.error.clone(), forum.list.error.is_none()),
        None => (None, false),
    }
}

pub fn forum_empty_words(searched: bool) -> &'static str {
    if searched {
        tr("forum.no_results_found")
    } else {
        tr("forum.there_are_no_posts_yet")
    }
}

pub fn forum_cards(
    posts: &ForumPosts,
    info: &ForumInfo,
    now: u64,
    ago: impl Fn(u64, u64) -> String,
) -> Vec<Card> {
    if let Some(Some(Ok(found))) = &posts.found {
        return found
            .iter()
            .map(|post| card(post, info, now, &ago))
            .collect();
    }
    let active = posts.active.iter().map(|post| card(post, info, now, &ago));
    let older = posts.older.iter().enumerate().map(|(index, post)| {
        let mut card = card(post, info, now, &ago);
        if index == 0 {
            card.heading = Some(tr("forum.older_posts"));
        }
        card
    });
    active.chain(older).collect()
}
