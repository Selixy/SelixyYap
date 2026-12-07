use std::sync::Arc;

use base64::Engine;

use crate::age_gate::AgeGate;
use crate::content_filter::{Filters, Media};
use crate::notices::{Notice, REACTIONS_FIELD, Reactions};
use crate::party::Joiner;
use crate::settings::{
    VARINT, fields, fixed64s, message, put_bytes, put_field, put_varint, wrapped_varint,
};

const VOICE_AND_VIDEO: u64 = 5;
const TEXT_AND_IMAGES: u64 = 6;
const NOTIFICATIONS: u64 = 7;
const PRIVACY: u64 = 8;

const LEGACY_SPAM_FILTER: u64 = 19;
const SPAM_FILTER: u64 = 27;
const NOTIFY_ONLINE: u64 = 25;
const NOTIFY_GO_LIVE: u64 = 26;
const DM_RESTRICTED_SERVERS: u64 = 3;
const DM_RESTRICTED_DEFAULT: u64 = 4;
const DM_RESTRICTED_DEFAULT_V2: u64 = 27;
const FRIEND_SOURCES: u64 = 11;
const ACTIVITY_RESTRICTED_SERVERS: u64 = 13;
const ACTIVITY_DEFAULT: u64 = 29;
const REQUESTS_RESTRICTED_SERVERS: u64 = 16;
const REQUESTS_RESTRICTED_DEFAULT: u64 = 17;

pub const MUTUAL_FRIENDS: u32 = 2;
pub const MUTUAL_GUILDS: u32 = 4;
pub const NO_RELATION: u32 = 8;
pub const EVERYONE: u32 = MUTUAL_FRIENDS | MUTUAL_GUILDS | NO_RELATION;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpamFilter {
    Off,
    NonFriends,
    Everyone,
}

impl SpamFilter {
    fn value(self) -> u32 {
        match self {
            Self::Off => 1,
            Self::NonFriends => 2,
            Self::Everyone => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sharing {
    AllServers,
    SmallServers,
    NoServers,
}

impl Sharing {
    fn value(self) -> u32 {
        match self {
            Self::AllServers => 1,
            Self::SmallServers => 2,
            Self::NoServers => 3,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scope {
    All(Option<Vec<String>>),
    Server(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    SpamFilter(SpamFilter),
    DirectMessages(Scope, bool),
    MessageRequests(Scope, bool),
    FriendSources(u32),
    ActivityDefault(Sharing),
    ActivityIn(String, bool),
    ActivityHiddenIn(Vec<String>),
    NotifyOnline(bool),
    NotifyGoLive(bool),
    PartyJoin(Joiner, bool),
    AgeGate(AgeGate, bool),
    ContentFilter(Media, Filters),
    Notice(Notice, bool),
    ReactionNotices(Reactions),
}

enum Value {
    Bool(bool),
    Plain(bool),
    Number(u32),
    Choice(u32),
    Ids(Vec<String>),
    Message(Vec<u8>),
}

struct Edit(u64, Value);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Privacy {
    text: Arc<[u8]>,
    notifications: Arc<[u8]>,
    privacy: Arc<[u8]>,
    voice: Arc<[u8]>,
}

fn decode(encoded: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .unwrap_or_default()
}

fn wrapper(value: u64) -> Vec<u8> {
    let mut wrapper = Vec::new();
    if value != 0 {
        put_varint(&mut wrapper, 1 << 3 | VARINT);
        put_varint(&mut wrapper, value);
    }
    wrapper
}

fn flag(group: &[u8], number: u64, default: bool) -> bool {
    message(group, number).map_or(default, |value| wrapped_varint(value) != 0)
}

pub(crate) fn varint_of(group: &[u8], number: u64) -> Option<u64> {
    fields(group)
        .filter_map(|(field, value)| match value {
            crate::settings::Field::Varint(value) if field == number => Some(value),
            _ => None,
        })
        .last()
}

fn servers_in(group: &[u8], number: u64) -> Vec<String> {
    fields(group)
        .filter(|(field, _)| *field == number)
        .flat_map(|(_, value)| fixed64s(value))
        .map(|id| id.to_string())
        .collect()
}

pub(crate) fn in_text(change: &Change) -> bool {
    group_of(change) == TEXT_AND_IMAGES
}

fn group_of(change: &Change) -> u64 {
    match change {
        Change::SpamFilter(_) | Change::AgeGate(..) | Change::ContentFilter(..) => {
            TEXT_AND_IMAGES
        }
        Change::Notice(Notice::GoLive, _) => VOICE_AND_VIDEO,
        Change::NotifyOnline(_)
        | Change::NotifyGoLive(_)
        | Change::Notice(..)
        | Change::ReactionNotices(_) => NOTIFICATIONS,
        _ => PRIVACY,
    }
}

fn with_server(mut ids: Vec<String>, server: &str, listed: bool) -> Vec<String> {
    ids.retain(|id| id != server);
    if listed {
        ids.push(server.to_owned());
    }
    ids
}

fn scoped(
    group: &[u8],
    scope: &Scope,
    allowed: bool,
    default: (u64, u64),
    servers: u64,
) -> Vec<Edit> {
    match scope {
        Scope::All(existing) => {
            let mut edits = vec![Edit(default.0, Value::Bool(!allowed))];
            if default.1 != 0 {
                edits.push(Edit(default.1, Value::Plain(!allowed)));
            }
            if let Some(every) = existing {
                let listed = if allowed { Vec::new() } else { every.clone() };
                edits.push(Edit(servers, Value::Ids(listed)));
            }
            edits
        }
        Scope::Server(server) => {
            let ids = with_server(servers_in(group, servers), server, !allowed);
            vec![Edit(servers, Value::Ids(ids))]
        }
    }
}

fn edits(change: &Change, group: &[u8]) -> Vec<Edit> {
    match change {
        Change::SpamFilter(filter) => vec![Edit(SPAM_FILTER, Value::Choice(filter.value()))],
        Change::DirectMessages(scope, allowed) => scoped(
            group,
            scope,
            *allowed,
            (DM_RESTRICTED_DEFAULT_V2, DM_RESTRICTED_DEFAULT),
            DM_RESTRICTED_SERVERS,
        ),
        Change::MessageRequests(scope, on) => scoped(
            group,
            scope,
            *on,
            (REQUESTS_RESTRICTED_DEFAULT, 0),
            REQUESTS_RESTRICTED_SERVERS,
        ),
        Change::FriendSources(flags) => vec![Edit(FRIEND_SOURCES, Value::Number(*flags))],
        Change::ActivityDefault(sharing) => {
            vec![Edit(ACTIVITY_DEFAULT, Value::Choice(sharing.value()))]
        }
        Change::ActivityIn(server, shared) => {
            let ids = with_server(
                servers_in(group, ACTIVITY_RESTRICTED_SERVERS),
                server,
                !shared,
            );
            vec![Edit(ACTIVITY_RESTRICTED_SERVERS, Value::Ids(ids))]
        }
        Change::ActivityHiddenIn(ids) => {
            vec![Edit(ACTIVITY_RESTRICTED_SERVERS, Value::Ids(ids.clone()))]
        }
        Change::NotifyOnline(on) => vec![Edit(NOTIFY_ONLINE, Value::Bool(*on))],
        Change::NotifyGoLive(on) => vec![Edit(NOTIFY_GO_LIVE, Value::Bool(*on))],
        Change::PartyJoin(joiner, on) => vec![Edit(joiner.field(), Value::Bool(*on))],
        Change::AgeGate(gate, on) => vec![Edit(gate.field(), Value::Bool(*on))],
        Change::ContentFilter(media, filters) => {
            vec![Edit(media.field(), Value::Message(filters.encode()))]
        }
        Change::Notice(notice, on) => vec![Edit(notice.field(), Value::Bool(*on))],
        Change::ReactionNotices(which) => {
            vec![Edit(REACTIONS_FIELD, Value::Choice(*which as u32))]
        }
    }
}

fn put(out: &mut Vec<u8>, Edit(number, value): &Edit) {
    match value {
        Value::Bool(on) => put_bytes(out, *number, &wrapper(u64::from(*on))),
        Value::Number(value) => put_bytes(out, *number, &wrapper(u64::from(*value))),
        Value::Plain(true) => {
            put_varint(out, number << 3 | VARINT);
            put_varint(out, 1);
        }
        Value::Choice(value) => {
            put_varint(out, number << 3 | VARINT);
            put_varint(out, u64::from(*value));
        }
        Value::Ids(ids) if !ids.is_empty() => {
            let packed: Vec<u8> = ids
                .iter()
                .filter_map(|id| id.parse::<u64>().ok())
                .flat_map(u64::to_le_bytes)
                .collect();
            put_bytes(out, *number, &packed);
        }
        Value::Message(bytes) => put_bytes(out, *number, bytes),
        Value::Plain(false) | Value::Ids(_) => {}
    }
}

pub(crate) fn rewrite(group: &[u8], change: &Change) -> Vec<u8> {
    let edits = edits(change, group);
    let mut out = Vec::with_capacity(group.len() + 16);
    for (number, field) in fields(group) {
        if edits.iter().all(|Edit(edited, _)| *edited != number) {
            put_field(&mut out, number, &field);
        }
    }
    for edit in &edits {
        put(&mut out, edit);
    }
    out
}

pub fn write(current: &str, change: &Change) -> String {
    let number = group_of(change);
    let data = decode(current);
    let group = rewrite(message(&data, number).unwrap_or_default(), change);
    let mut settings = Vec::new();
    put_bytes(&mut settings, number, &group);
    base64::engine::general_purpose::STANDARD.encode(settings)
}

impl Privacy {
    fn group(&mut self, number: u64) -> &mut Arc<[u8]> {
        match number {
            TEXT_AND_IMAGES => &mut self.text,
            NOTIFICATIONS => &mut self.notifications,
            VOICE_AND_VIDEO => &mut self.voice,
            _ => &mut self.privacy,
        }
    }

    pub fn update(&mut self, encoded: &str) {
        let data = decode(encoded);
        for number in [VOICE_AND_VIDEO, TEXT_AND_IMAGES, NOTIFICATIONS, PRIVACY] {
            if let Some(group) = message(&data, number) {
                *self.group(number) = group.into();
            }
        }
    }

    pub fn apply(&mut self, change: &Change) {
        let number = group_of(change);
        let group = self.group(number);
        *group = rewrite(group, change).into();
    }

    pub fn spam_filter(&self) -> SpamFilter {
        let older = message(&self.text, LEGACY_SPAM_FILTER).map(wrapped_varint);
        match varint_of(&self.text, SPAM_FILTER).filter(|value| *value != 0) {
            Some(1) => SpamFilter::Off,
            Some(3) => SpamFilter::Everyone,
            Some(_) => SpamFilter::NonFriends,
            None => match older {
                Some(0) => SpamFilter::Off,
                Some(2) => SpamFilter::Everyone,
                _ => SpamFilter::NonFriends,
            },
        }
    }

    fn dms_restricted_by_default(&self) -> bool {
        match message(&self.privacy, DM_RESTRICTED_DEFAULT_V2) {
            Some(value) => wrapped_varint(value) != 0,
            None => varint_of(&self.privacy, DM_RESTRICTED_DEFAULT).is_some_and(|on| on != 0),
        }
    }

    pub fn dms_allowed(&self, server: Option<&str>) -> bool {
        match server {
            None => !self.dms_restricted_by_default(),
            Some(server) => !servers_in(&self.privacy, DM_RESTRICTED_SERVERS)
                .iter()
                .any(|id| id == server),
        }
    }

    pub fn message_requests(&self, server: Option<&str>) -> bool {
        self.dms_allowed(server)
            && match server {
                None => !flag(&self.privacy, REQUESTS_RESTRICTED_DEFAULT, false),
                Some(server) => !servers_in(&self.privacy, REQUESTS_RESTRICTED_SERVERS)
                    .iter()
                    .any(|id| id == server),
            }
    }

    pub fn friend_sources(&self) -> u32 {
        message(&self.privacy, FRIEND_SOURCES)
            .map_or(EVERYONE, |value| wrapped_varint(value) as u32)
    }

    pub(crate) fn privacy_flag(&self, number: u64, default: bool) -> bool {
        flag(&self.privacy, number, default)
    }

    pub(crate) fn text_flag(&self, number: u64, default: bool) -> bool {
        flag(&self.text, number, default)
    }

    pub(crate) fn text(&self) -> &[u8] {
        &self.text
    }

    pub(crate) fn voice(&self) -> &[u8] {
        &self.voice
    }

    pub(crate) fn notifications(&self) -> &[u8] {
        &self.notifications
    }

    pub fn sharing(&self) -> Sharing {
        match varint_of(&self.privacy, ACTIVITY_DEFAULT) {
            Some(2) => Sharing::SmallServers,
            Some(3) => Sharing::NoServers,
            _ => Sharing::AllServers,
        }
    }

    pub fn hidden_in(&self) -> Vec<String> {
        servers_in(&self.privacy, ACTIVITY_RESTRICTED_SERVERS)
    }

    pub fn notify_online(&self) -> bool {
        flag(&self.notifications, NOTIFY_ONLINE, true)
    }

    pub fn notify_go_live(&self) -> bool {
        flag(&self.notifications, NOTIFY_GO_LIVE, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(group: u64, fields: &[u8]) -> String {
        let mut settings = Vec::new();
        put_bytes(&mut settings, group, fields);
        base64::engine::general_purpose::STANDARD.encode(settings)
    }

    #[test]
    fn a_change_keeps_the_fields_of_its_group_it_doesnt_know() {
        let mut unknown = Vec::new();
        put_bytes(&mut unknown, 99, &[1, 2, 3]);
        let current = settings(PRIVACY, &unknown);
        let written = write(&current, &Change::FriendSources(MUTUAL_GUILDS));
        let mut privacy = Privacy::default();
        privacy.update(&written);
        assert_eq!(privacy.friend_sources(), MUTUAL_GUILDS);
        assert_eq!(message(&privacy.privacy, 99), Some(&[1u8, 2, 3][..]));
        assert_eq!(privacy.text.len(), 0);
    }

    #[test]
    fn direct_messages_follow_the_default_and_each_servers_list() {
        let mut privacy = Privacy::default();
        assert!(privacy.dms_allowed(None) && privacy.message_requests(Some("5")));
        privacy.apply(&Change::DirectMessages(Scope::Server("5".into()), false));
        assert!(!privacy.dms_allowed(Some("5")) && privacy.dms_allowed(Some("6")));
        assert!(!privacy.message_requests(Some("5")));
        let every = vec!["5".to_owned(), "6".to_owned()];
        privacy.apply(&Change::DirectMessages(Scope::All(Some(every)), false));
        assert!(!privacy.dms_allowed(None) && !privacy.dms_allowed(Some("6")));
        privacy.apply(&Change::DirectMessages(Scope::All(Some(Vec::new())), true));
        assert!(privacy.dms_allowed(None) && privacy.dms_allowed(Some("5")));
        privacy.apply(&Change::MessageRequests(Scope::All(None), false));
        assert!(!privacy.message_requests(None) && privacy.dms_allowed(None));
    }

    #[test]
    fn applying_a_change_reads_as_discord_will_send_it_back() {
        let change = Change::ActivityIn("7".into(), false);
        let mut shown = Privacy::default();
        shown.apply(&change);
        let mut sent = Privacy::default();
        sent.update(&write("", &change));
        assert_eq!(shown, sent);
        assert_eq!(sent.hidden_in(), ["7"]);
        sent.apply(&Change::ActivityIn("7".into(), true));
        assert!(sent.hidden_in().is_empty());
        sent.apply(&Change::ActivityDefault(Sharing::SmallServers));
        assert_eq!(sent.sharing(), Sharing::SmallServers);
    }

    #[test]
    fn the_spam_filter_falls_back_to_the_older_setting_then_the_recommendation() {
        let mut privacy = Privacy::default();
        assert_eq!(privacy.spam_filter(), SpamFilter::NonFriends);
        privacy.update(&settings(TEXT_AND_IMAGES, &{
            let mut group = Vec::new();
            put_bytes(&mut group, LEGACY_SPAM_FILTER, &[]);
            group
        }));
        assert_eq!(privacy.spam_filter(), SpamFilter::Off);
        privacy.apply(&Change::SpamFilter(SpamFilter::Everyone));
        assert_eq!(privacy.spam_filter(), SpamFilter::Everyone);
    }

    #[test]
    fn notifications_default_on_and_a_false_one_is_an_empty_wrapper() {
        let mut privacy = Privacy::default();
        assert!(privacy.notify_online() && privacy.notify_go_live());
        privacy.apply(&Change::NotifyGoLive(false));
        assert!(privacy.notify_online() && !privacy.notify_go_live());
    }
}
