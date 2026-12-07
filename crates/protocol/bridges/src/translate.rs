use std::sync::Arc;

use super::{
    view::{Media, View},
    wire::{self, Chat, Message},
};
use selixyyap_model::chat::{
        Attachment, ChannelMark, ChatMessage, ChatRoom, Delivery, Fetch, GroupPlace, MarkKind,
        Notification, Placement, Reacts, Reaction, Receipt,
    };
use selixyyap_model::network::Network;

const UPLOAD_LIMIT: u64 = 64 * 1024 * 1024;

pub fn picture_address(avatar: &str) -> Option<String> {
    match avatar {
        "" => None,
        path if path.starts_with('/') || path.chars().nth(1) == Some(':') => {
            Some(format!("file:{path}"))
        }
        link => Some(link.to_owned()),
    }
}

fn display_name(chat: &Chat) -> String {
    if !chat.name.is_empty() {
        return chat.name.clone();
    }
    chat.id.splitn(3, ':').nth(2).unwrap_or(&chat.id).to_owned()
}

pub fn room(chat: &Chat) -> ChatRoom {
    let network = Network::of(&chat.id);
    let mut room = ChatRoom {
        thread_owner: None,
        id: chat.id.clone(),
        network,
        capabilities: network.capabilities(),
        last_activity: (chat.last_message > 0).then(|| chat.last_message as u64 * 1000),
        name: display_name(chat),
        direct: true,
        voice: false,
        encrypted: false,
        members: match chat.members {
            0 if chat.direct => 2,
            known => known,
        },
        unread: chat.unread,
        mentions: chat.mentions,
        muted: chat.muted,
        last_read: None,
        locked: false,
        join_locked: false,
        read_only: chat.read_only,
        reacts: Reacts::Any,
        slowed: false,
        timed_out_until: None,
        category: String::new(),
        category_id: None,
        request: false,
        person: None,
        people: vec![],
        ringing: vec![],
        incoming: false,
        avatar: picture_address(&chat.avatar),
        decoration: None,
        nameplate: None,
        style: None,
        upload_limit: UPLOAD_LIMIT,
        presence: None,
        activity: None,
        activities: Default::default(),
        parent: None,
        forum: false,
        mark: ChannelMark {
            kind: if chat.announcement {
                MarkKind::Announcement
            } else {
                MarkKind::Plain
            },
            ..Default::default()
        },
        unlisted: false,
        tag: None,
        official: false,
        empty: chat.last_message == 0,
        preview: None,
        voice_started: None,
        group: GroupPlace {
            community: chat.community,
            parent: Some(chat.parent.clone()).filter(|parent| !parent.is_empty()),
            archived: chat.archived,
            is_group: !chat.direct,
            position: chat.position,
            contact: chat.trusted && chat.direct,
        },
    };
    settle(&mut room);
    room
}

pub fn settle(room: &mut ChatRoom) {
    room.direct = !room.leaves_dms();
}

pub fn item(id: &str) -> String {
    format!("b:{id}")
}

pub fn id_of(item: &str) -> &str {
    item.strip_prefix("b:").unwrap_or(item)
}

fn author(wire: &Message, view: &View) -> String {
    let known = view.person(wire).map(|person| person.name.as_str()).filter(|name| !name.is_empty());
    match (known, wire.mine) {
        (Some(name), _) => name.to_owned(),
        (None, true) => super::model::OWN_AUTHOR.to_owned(),
        (None, false) => wire.sender_name.clone(),
    }
}

fn avatar(wire: &Message, view: &View) -> Option<String> {
    let own = view.person(wire).and_then(|person| picture_address(&person.avatar));
    match wire.mine {
        true => own,
        false => own.or_else(|| view.peer_avatar.clone()),
    }
}

pub const LOCAL: &str = "pending:";

pub(super) fn receipt(wire: &Message, view: &View) -> Receipt {
    match (wire.mine, wire.id.starts_with(LOCAL)) {
        (false, _) => Receipt::None,
        (true, true) => Receipt::Sending,
        (true, false) => view.levels.get(&wire.id).copied().unwrap_or(Receipt::Sent),
    }
}

pub fn message(wire: &Message, view: &View) -> ChatMessage {
    let timestamp = wire.time.max(0) as u64;
    let local = wire.id.starts_with(LOCAL);
    ChatMessage {
        id: item(&wire.id),
        item: item(&wire.id),
        author: author(wire, view),
        avatar: avatar(wire, view),
        sender: wire.sender.clone(),
        body: wire.text.clone(),
        mentions: mentions(wire, view),
        time: selixyyap_i18n::clock::time(timestamp),
        timestamp,
        own: wire.mine,
        edited: wire.edited,
        delivery: if local { Delivery::Sending } else { Delivery::Sent },
        receipt: receipt(wire, view),
        reactions: reactions(wire),
        attachments: wire.attachments.iter().map(|file| attachment(file, view)).collect(),
        can_reply: !local,
        can_edit: wire.mine && !wire.text.is_empty() && !local,
        can_delete: wire.mine && !local,
        can_react: !local,
        ..Default::default()
    }
}

fn mentions(wire: &Message, view: &View) -> Vec<selixyyap_model::mention::Mentioned> {
    if !wire.text.contains('@') {
        return Vec::new();
    }
    let listed = wire.mentions.iter().map(|mention| (mention.id.as_str(), mention.name.as_str()));
    let known = view
        .people
        .iter()
        .map(|(id, person)| (id.as_str(), person.name.as_str()))
        .chain(view.names.iter().map(|(id, name)| (id.as_str(), name.as_str())));
    let mut found: Vec<selixyyap_model::mention::Mentioned> = Vec::new();
    for (id, name) in listed.chain(known).filter(|(_, name)| name.chars().count() > 1) {
        let text = format!("@{name}");
        if found.iter().any(|mentioned| mentioned.text == text) {
            continue;
        }
        let at: Vec<usize> = wire
            .text
            .match_indices(&text)
            .filter(|(at, _)| {
                !wire.text[at + text.len()..]
                    .chars()
                    .next()
                    .is_some_and(char::is_alphanumeric)
            })
            .map(|(at, _)| at)
            .collect();
        if !at.is_empty() {
            found.push(selixyyap_model::mention::Mentioned {
                text,
                target: selixyyap_model::mention::Target::User(id.to_owned()),
                color: None,
                at,
            });
        }
    }
    found
}

const AUTO_LIMIT: u64 = 25 * 1024 * 1024;

fn automatic(wire: &wire::Attachment) -> bool {
    matches!(wire.kind.as_str(), "image" | "sticker") && wire.size <= AUTO_LIMIT
}

fn label(wire: &wire::Attachment) -> String {
    if !wire.name.is_empty() {
        return wire.name.clone();
    }
    match wire.kind.as_str() {
        "voice" => "Voice message",
        "audio" => "Audio",
        "video" => "Video",
        "sticker" => "Sticker",
        "image" => "Picture",
        _ => "File",
    }
    .to_owned()
}

fn attachment(wire: &wire::Attachment, view: &View) -> Attachment {
    let media = view.media.get(&wire.id);
    let (preview, path) = match media {
        Some(Media::Ready { path, preview }) => (preview.clone(), Some(path)),
        _ => (None, None),
    };
    let fetch = match media {
        Some(_) => Fetch::Done,
        None if !automatic(wire) => Fetch::Done,
        None if view.trusts() => Fetch::Wanted,
        None => Fetch::Locked,
    };
    Attachment {
        id: None,
        name: label(wire),
        size: (wire.size > 0).then_some(wire.size),
        image: matches!(wire.kind.as_str(), "image" | "sticker"),
        dimensions: None,
        preview: preview.or_else(|| view.thumbs.get(&wire.id).cloned()),
        preview_failed: matches!(media, Some(Media::Failed)),
        text: Default::default(),
        fetch,
        placement: Placement::Message,
        spoiler: false,
        video: wire.kind == "video",
        gif: None,
        url: path
            .map(|path| format!("file:{}", path.display()))
            .or_else(|| (!wire.path.is_empty()).then(|| format!("file:{}", wire.path)))
            .map(Arc::from),
        description: None,
    }
}

fn reactions(wire: &Message) -> Vec<Reaction> {
    wire.reactions
        .iter()
        .map(|reaction| Reaction {
            key: reaction.emoji.clone(),
            count: reaction.senders.len().max(1),
            mine: reaction.senders.iter().any(|sender| sender == "me"),
        })
        .collect()
}

pub fn notification(wire: &Message) -> Notification {
    let body = if wire.text.trim().is_empty() {
        match wire.attachments.first().map(|file| file.kind.as_str()) {
            Some("image") => "Sent a picture",
            Some(_) => "Sent a file",
            None => "Sent a message",
        }
        .to_owned()
    } else {
        selixyyap_model::chat::notification_text(&wire.text)
    };
    Notification {
        room: wire.chat.clone(),
        author: wire.sender_name.clone(),
        body,
        avatar: None,
        mention: wire.mentions_me,
    }
}
