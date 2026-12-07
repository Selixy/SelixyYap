use std::{rc::Rc, sync::Arc};

use selixyyap_chat::grouped;
use selixyyap_core::{
    chat::{self, ChatMessage},
    clock,
};

use super::Marks;

pub(crate) const EDGE_HEIGHT: f32 = 42.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edge {
    Start,
    Loading,
    Failed,
    More,
}

impl Edge {
    pub(super) fn loading(loading: bool, failed: bool) -> Self {
        if loading {
            Self::Loading
        } else if failed {
            Self::Failed
        } else {
            Self::More
        }
    }
}

#[derive(Clone)]
pub(crate) struct Row {
    pub message: Arc<ChatMessage>,
    pub day: bool,
    pub unread: bool,
    pub grouped: bool,
    pub fresh: bool,
    pub replying: bool,
    pub editing: bool,
    pub above: Option<Edge>,
    pub below: Option<Edge>,
}

impl PartialEq for Row {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.message, &other.message)
            && self.day == other.day
            && self.unread == other.unread
            && self.grouped == other.grouped
            && self.fresh == other.fresh
            && self.replying == other.replying
            && self.editing == other.editing
            && self.above == other.above
            && self.below == other.below
    }
}

impl Row {
    pub(crate) fn same_item(&self, other: &Self) -> bool {
        self.message.item == other.message.item
    }

    pub(crate) fn shows(rows: &[Self], messages: &[Arc<ChatMessage>]) -> bool {
        rows.len() == messages.len()
            && rows
                .iter()
                .zip(messages)
                .all(|(row, message)| Arc::ptr_eq(&row.message, message))
    }
}

pub(crate) fn rows(messages: &[Arc<ChatMessage>], marks: &Marks) -> Rc<[Row]> {
    let first_new = chat::first_new(messages, marks.seen.as_deref());
    let mut previous: Option<(&ChatMessage, String)> = None;
    let mut rows = Vec::with_capacity(messages.len());
    for (index, message) in messages.iter().enumerate() {
        let date = clock::day(message.timestamp);
        let day = match &previous {
            Some((_, before)) => !date.is_empty() && *before != date,
            None => !date.is_empty() && marks.history_start,
        };
        let unread = marks.first_unread.as_ref() == Some(&message.item);
        let before = previous.as_ref().map(|(message, _)| *message);
        rows.push(Row {
            message: message.clone(),
            day,
            unread,
            grouped: !day && !unread && grouped(before, message),
            fresh: index >= first_new,
            replying: marks.reply.as_ref() == Some(&message.item),
            editing: marks.edit.as_ref() == Some(&message.item),
            above: marks.above().filter(|_| index == 0),
            below: marks.below().filter(|_| index + 1 == messages.len()),
        });
        previous = Some((message, date));
    }
    rows.into()
}
