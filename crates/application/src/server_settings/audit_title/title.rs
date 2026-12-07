use selixyyap_i18n::i18n::tr;
use selixyyap_model::chat::{AuditChange, AuditEntry};

use super::kinds::{channel_kind, featured_kind, thread_kind};
use super::said::{Piece, counted, number, said};
use super::table::{
    ACTIONS, AUTOMOD_FLAGGED_PROFILE, CHANNELS, DELETED_MESSAGES_BY, DELETED_MESSAGES_IN,
    DISCONNECTED_SOME, DISCONNECTED_USERS, MADE_CHANGES, MEMBERS, MESSAGES, MOVED_CHANNELS,
    MOVED_ROLES, MOVED_SOME, MOVED_USERS, PRUNED, ROLES, SENTENCES, SOME_USERS,
    STAGE_ENDED_INACTIVE, USERS, USERS_OVER,
};

pub(crate) struct Names {
    pub(crate) actor: String,
    pub(crate) target: String,
    pub(crate) channel: String,
    pub(crate) day: String,
    pub(crate) member: Option<String>,
    pub(crate) person: bool,
}

type Sentence = (&'static str, (String, bool), String);

fn moved(entry: &AuditEntry, member: Option<String>, count: u64) -> Sentence {
    let options = &entry.options;
    let unique = number(&options["unique_count"]).filter(|unique| *unique >= 1);
    let who = match (unique, options["unique_overflow"].as_str()) {
        (None, _) => None,
        (Some(unique), Some("1")) => {
            Some((tr(USERS_OVER).replace("{n}", &unique.to_string()), true))
        }
        (Some(1), _) if member.is_some() => member.map(|member| (member, false)),
        (Some(unique), _) => Some((counted(unique, SOME_USERS), true)),
    };
    let counts = (counted(count, USERS), true);
    match (who, entry.action == 26) {
        (Some(who), true) => (MOVED_SOME, who, counted(count, ACTIONS)),
        (Some(who), false) => (DISCONNECTED_SOME, who, counted(count, ACTIONS)),
        (None, true) => (MOVED_USERS, counts, String::new()),
        (None, false) => (DISCONNECTED_USERS, counts, String::new()),
    }
}

fn listed(action: u16) -> &'static str {
    SENTENCES
        .iter()
        .find(|(known, _)| *known == action)
        .map_or(MADE_CHANGES, |(_, key)| key)
}

fn sentence(
    entry: &AuditEntry,
    changes: &[AuditChange],
    member: Option<String>,
) -> Option<Sentence> {
    let options = &entry.options;
    let count = number(&options["count"]).unwrap_or_default();
    let counting = |key: &'static str, phrase| {
        Some((key, (counted(count, phrase), true), String::new()))
    };
    let plain = |key: &'static str| Some((key, (String::new(), true), String::new()));
    let profile = options["auto_moderation_rule_trigger_type"].as_str() == Some("6");
    match entry.action {
        10 => plain(channel_kind(changes)),
        16 => counting(MOVED_CHANNELS, CHANNELS),
        21 => {
            let removed = number(&options["members_removed"])
                .filter(|removed| *removed != 0)
                .unwrap_or(count);
            Some((PRUNED, (counted(removed, MEMBERS), true), String::new()))
        }
        26 | 27 => Some(moved(entry, member, count)),
        33 => counting(MOVED_ROLES, ROLES),
        72 => counting(DELETED_MESSAGES_BY, MESSAGES),
        73 => counting(DELETED_MESSAGES_IN, MESSAGES),
        85 if entry.user.is_none() => plain(STAGE_ENDED_INACTIVE),
        110 => plain(thread_kind(changes)),
        144 if profile => plain(AUTOMOD_FLAGGED_PROFILE),
        171 => plain(featured_kind(changes)),
        180 => None,
        action => plain(listed(action)),
    }
}

pub(crate) fn title(entry: &AuditEntry, changes: &[AuditChange], names: Names) -> Vec<Piece> {
    let Some((key, count, actions)) = sentence(entry, changes, names.member) else {
        return Vec::new();
    };
    let values = [
        (names.actor, false),
        (names.target, !names.person),
        (names.channel, true),
        (names.day, true),
        count,
        (actions, true),
    ];
    said(tr(key), &values)
}

#[cfg(test)]
mod tests {
    use selixyyap_i18n::i18n::{Language, pin_language};
    use serde_json::json;

    use super::*;

    #[test]
    fn a_title_reads_in_the_chosen_language() {
        pin_language(Language::from_code("fr"));
        let entry = AuditEntry {
            id: "1".into(),
            action: 72,
            target: Some("5".into()),
            user: Some("1".into()),
            reason: None,
            changes: vec![],
            options: json!({"count": "3"}),
        };
        let names = Names {
            actor: "alice".into(),
            target: "mallory".into(),
            channel: "#général".into(),
            day: String::new(),
            member: None,
            person: true,
        };
        let pieces = title(&entry, &[], names);
        pin_language(None);
        assert_eq!(
            pieces,
            [
                Piece::Text("alice".into()),
                Piece::Text(" a supprimé ".into()),
                Piece::Bold("3\u{a0}messages".into()),
                Piece::Text(" de ".into()),
                Piece::Text("mallory".into()),
                Piece::Text(" dans ".into()),
                Piece::Bold("#général".into()),
            ]
        );
    }
}
