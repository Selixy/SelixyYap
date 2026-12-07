use std::collections::HashMap;

use super::{
    translate::picture_address,
    view::Person,
    wire::{Line, Member},
};
use selixyyap_model::chat::{ChatMember, Role};
use selixyyap_i18n::i18n::tr;

const CREATOR: &str = "creator";
const ADMIN: &str = "admin";

fn rank(member: &Member) -> u8 {
    match member.admin.as_str() {
        CREATOR => 0,
        ADMIN => 1,
        _ => 2,
    }
}

fn name_of(member: &Member, known: Option<&Person>) -> String {
    [
        member.name.as_str(),
        known.map_or("", |person| person.name.as_str()),
        member.handle.as_str(),
    ]
    .into_iter()
    .find(|name| !name.is_empty())
    .map_or_else(|| member.id.clone(), str::to_owned)
}

fn heading(rank: u8, count: usize) -> String {
    let words = match rank {
        0 => tr("bridges.members.creator"),
        1 => tr("common.admins"),
        _ => tr("common.members"),
    };
    format!("{words} — {count}")
}

pub(super) fn chat_members(
    wires: &[Member],
    people: &HashMap<String, Person>,
) -> Vec<ChatMember> {
    let mut named: Vec<(u8, String, &Member)> = wires
        .iter()
        .map(|member| (rank(member), name_of(member, people.get(&member.id)), member))
        .collect();
    named.sort_by_cached_key(|(rank, name, _)| (*rank, name.to_lowercase()));
    let counts = |wanted: u8| named.iter().filter(|(rank, ..)| *rank == wanted).count();
    let counts = [counts(0), counts(1), counts(2)];
    named
        .into_iter()
        .map(|(rank, name, member)| {
            let known = people.get(&member.id);
            let avatar = picture_address(&member.avatar)
                .or_else(|| known.and_then(|person| picture_address(&person.avatar)));
            ChatMember {
                bot: false,
                verified_app: false,
                id: member.id.clone(),
                name,
                username: Some(member.handle.clone()).filter(|handle| !handle.is_empty()),
                role: if rank < 2 { Role::Admin } else { Role::Member },
                avatar,
                group: Some(heading(rank, counts[usize::from(rank)])),
                group_icon: None,
                role_icon: None,
                presence: None,
                color: None,
                activity: None,
                activities: Default::default(),
                roles: Default::default(),
                timed_out_until: None,
                tag: None,
                decoration: None,
                nameplate: None,
                style: None,
                boosting_since: None,
            }
        })
        .collect()
}

pub(super) fn parse<T: serde::de::DeserializeOwned>(line: &Line) -> Result<T, &'static str> {
    match (&line.error, &line.result) {
        (None, Some(result)) => serde_json::from_value(result.clone())
            .map_err(|_| tr("bridges.members.the_messenger_s_answer_wasn_t_understood")),
        (None, None) => Err(tr("bridges.members.the_messenger_gave_nothing")),
        (Some(_), _) => Err(tr("bridges.members.the_messenger_couldn_t_say")),
    }
}
