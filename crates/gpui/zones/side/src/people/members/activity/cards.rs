// Filtrage et préparation des cartes d'activité visibles pour le salon ouvert.

use selixyyap_core::{
    application::AppState,
    chat::{ChatMember, FeedEntry, FeedKind, FeedPerson, Presence},
    selixyyap_discord::activity::{Activity, Kind as ActivityKind},
};

use super::time::subtitle;

#[derive(Clone, PartialEq, Eq)]
pub struct ActivityCard {
    pub user: String,
    pub name: String,
    pub avatar: Option<String>,
    pub color: Option<u32>,
    pub title: String,
    pub subtitle: String,
    pub picture: Option<String>,
    pub kind: FeedKind,
    pub live: bool,
}

fn kind_matches(activity: ActivityKind, feed: FeedKind) -> bool {
    match feed {
        FeedKind::Game | FeedKind::Launched | FeedKind::TopGame => {
            matches!(activity, ActivityKind::Playing | ActivityKind::Competing)
        }
        FeedKind::Listened | FeedKind::TopArtist => activity == ActivityKind::Listening,
        FeedKind::Watched => {
            matches!(activity, ActivityKind::Watching | ActivityKind::Streaming)
        }
    }
}

fn matching_activity<'a>(member: &'a ChatMember, entry: &FeedEntry) -> Option<&'a Activity> {
    member
        .activities
        .iter()
        .find(|activity| {
            kind_matches(activity.kind, entry.kind)
                && activity.name.eq_ignore_ascii_case(&entry.title)
        })
        .or_else(|| {
            member
                .activities
                .iter()
                .find(|activity| kind_matches(activity.kind, entry.kind))
        })
}

fn build_one(
    entry: &FeedEntry,
    person: &FeedPerson,
    member: Option<&ChatMember>,
    now_ms: u64,
) -> Option<ActivityCard> {
    let live = entry.live_at(now_ms);
    if live && member.is_some_and(|member| member.presence == Some(Presence::Offline)) {
        return None;
    }
    let presence = live
        .then(|| member.and_then(|member| matching_activity(member, entry)))
        .flatten();
    let started_ms = presence.and_then(|item| item.start).unwrap_or(entry.at_ms);
    let picture = presence
        .and_then(|item| item.large_image.as_deref())
        .or(entry.picture.as_deref())
        .map(str::to_owned);
    let avatar = (!person.avatar.is_empty())
        .then(|| person.avatar.to_string())
        .or_else(|| member.and_then(|member| member.avatar.clone()));
    let name = member.map_or_else(|| person.name.to_string(), |member| member.name.clone());
    Some(ActivityCard {
        user: person.id.to_string(),
        name,
        avatar,
        color: member.and_then(|member| member.color),
        title: entry.title.to_string(),
        subtitle: subtitle(entry, started_ms, now_ms),
        picture,
        kind: entry.kind,
        live,
    })
}

pub fn build_cards(state: &AppState, members: &[ChatMember], now_ms: u64) -> Vec<ActivityCard> {
    let Some((room, people)) = &state.activity_people else {
        return Vec::new();
    };
    if state.selected.as_deref() != Some(room.as_str()) {
        return Vec::new();
    }
    state
        .activity_feed
        .iter()
        .filter_map(|entry| {
            let person = people.iter().find(|person| person.id == entry.author)?;
            let member = members.iter().find(|member| member.id == &*entry.author);
            build_one(entry, person, member, now_ms)
        })
        .collect()
}
