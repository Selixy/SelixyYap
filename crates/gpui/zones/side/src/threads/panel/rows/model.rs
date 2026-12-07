use std::{rc::Rc, sync::Arc};

use selixyyap_chat::grouped;
use selixyyap_core::{
    application::{AppState, Compose},
    chat::{self, ChatMessage},
    clock,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Start,
    Loading,
    Failed,
    More,
}

#[derive(Clone)]
pub struct Row {
    pub message: Arc<ChatMessage>,
    pub day: bool,
    pub grouped: bool,
    pub fresh: bool,
    pub replying: bool,
    pub editing: bool,
    pub above: Option<Edge>,
}

impl PartialEq for Row {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.message, &other.message)
            && self.day == other.day
            && self.grouped == other.grouped
            && self.fresh == other.fresh
            && self.replying == other.replying
            && self.editing == other.editing
            && self.above == other.above
    }
}

pub fn rows(state: &AppState) -> Rc<[Row]> {
    let Some(aside) = &state.aside else {
        return Rc::new([]);
    };
    let above = if aside.loading_history {
        Edge::Loading
    } else if aside.history_failed {
        Edge::Failed
    } else if aside.history_start {
        Edge::Start
    } else {
        Edge::More
    };
    let reply = state
        .aside_compose()
        .map(|Compose::Reply { item, .. }| item.as_str());
    let edited = state
        .edit()
        .filter(|edit| edit.room == aside.room)
        .map(|edit| edit.item.as_str());
    let first_new = chat::first_new(&aside.messages, aside.seen.as_deref());
    let mut previous: Option<(&ChatMessage, String)> = None;
    let mut rows = Vec::with_capacity(aside.messages.len());
    for (index, message) in aside.messages.iter().enumerate() {
        let date = clock::day(message.timestamp);
        let day = match &previous {
            Some((_, before)) => !date.is_empty() && *before != date,
            None => !date.is_empty() && aside.history_start,
        };
        let before = previous.as_ref().map(|(message, _)| *message);
        rows.push(Row {
            message: message.clone(),
            day,
            grouped: !day && grouped(before, message),
            fresh: index >= first_new,
            replying: reply == Some(message.item.as_str()),
            editing: edited == Some(message.item.as_str()),
            above: (index == 0).then_some(above),
        });
        previous = Some((message, date));
    }
    rows.into()
}
