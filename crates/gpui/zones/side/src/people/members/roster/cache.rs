use std::sync::Arc;

use gpui::SharedString;
use selixyyap_core::chat::ChatMember;

use super::line::{Line, lines};

pub enum Row<'a> {
    Heading(&'a SharedString),
    Member(&'a ChatMember),
}

#[derive(Default)]
pub struct Roster {
    room: Option<String>,
    members: Arc<Vec<ChatMember>>,
    lines: Vec<Line>,
}

impl Roster {
    pub fn follow(&mut self, room: Option<&str>, members: &Arc<Vec<ChatMember>>) -> bool {
        let moved = self.room.as_deref() != room;
        if moved {
            self.room = room.map(str::to_owned);
        }
        if !Arc::ptr_eq(&self.members, members) {
            self.members = Arc::clone(members);
            self.lines = lines(members);
        }
        moved
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn row(&self, index: usize) -> Option<Row<'_>> {
        match self.lines.get(index)? {
            Line::Heading(text) => Some(Row::Heading(text)),
            Line::Member(member) => self.members.get(*member).map(Row::Member),
        }
    }
}
