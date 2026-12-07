use std::sync::Arc;

use gpui::SharedString;
use selixyyap_core::chat::{Activities, NameStyle, Nameplate, Presence, ServerTag};
use selixyyap_gpui_kit::Icon;
use selixyyap_nav::ThreadRow;

use super::TopKind;

#[derive(Clone, PartialEq)]
pub(crate) struct Channel {
    pub(crate) id: String,
    pub(crate) name: SharedString,
    pub(crate) icon: Icon,
    pub(crate) selected: bool,
    pub(crate) unread: bool,
    pub(crate) muted: bool,
    pub(crate) mentions: u64,
    pub(crate) thread: bool,
    pub(crate) continues: bool,
}

#[derive(Clone, PartialEq)]
pub(crate) struct Direct {
    pub(crate) id: String,
    pub(crate) name: SharedString,
    pub(crate) avatar: Option<String>,
    pub(crate) decoration: Option<Arc<str>>,
    pub(crate) presence: Option<Presence>,
    pub(crate) status: Option<SharedString>,
    pub(crate) activities: Activities,
    pub(crate) voice: Option<(Arc<str>, bool)>,
    pub(crate) typing: bool,
    pub(crate) selected: bool,
    pub(crate) unread: bool,
    pub(crate) muted: bool,
    pub(crate) mentions: u64,
    pub(crate) call: bool,
    pub(crate) official: bool,
    pub(crate) tag: Option<ServerTag>,
    pub(crate) style: Option<NameStyle>,
    pub(crate) nameplate: Option<Arc<Nameplate>>,
}

#[derive(Clone, PartialEq)]
pub(crate) struct Person {
    pub(crate) room: String,
    pub(crate) id: String,
    pub(crate) name: SharedString,
    pub(crate) avatar: Option<String>,
    pub(crate) muted: bool,
    pub(crate) deafened: bool,
    pub(crate) video: bool,
    pub(crate) streaming: bool,
    pub(crate) speaking: bool,
    pub(crate) watchable: bool,
}

#[derive(Clone, PartialEq)]
pub(crate) struct TopItem {
    pub(crate) kind: TopKind,
    pub(crate) label: SharedString,
    pub(crate) badge: Option<u64>,
    pub(crate) selected: bool,
}

#[derive(Clone, PartialEq)]
pub(crate) enum Line {
    Top(TopItem),
    DmHeading,
    Boost {
        boosts: u32,
    },
    Pinned,
    PinnedEnd,
    Divider,
    Heading {
        name: SharedString,
        fold: String,
        collapsed: bool,
    },
    Channel(Box<Channel>),
    Direct(Box<Direct>),
    Person(Box<Person>),
    Empty(&'static str),
}

impl ThreadRow for Line {
    fn is_thread(&self) -> bool {
        matches!(self, Self::Channel(channel) if channel.thread)
    }

    fn continue_thread(&mut self) {
        if let Self::Channel(channel) = self {
            channel.continues = true;
        }
    }
}

impl Line {
    pub(crate) fn top(kind: TopKind, label: &str, badge: Option<u64>, selected: bool) -> Self {
        Self::Top(TopItem {
            kind,
            label: SharedString::from(label.to_owned()),
            badge,
            selected,
        })
    }

    pub(crate) fn same_slot(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Top(one), Self::Top(two)) => one.kind == two.kind,
            (Self::DmHeading, Self::DmHeading)
            | (Self::Boost { .. }, Self::Boost { .. })
            | (Self::Divider, Self::Divider) => true,
            (Self::Heading { fold: one, .. }, Self::Heading { fold: two, .. }) => one == two,
            (Self::Channel(one), Self::Channel(two)) => one.id == two.id,
            (Self::Direct(one), Self::Direct(two)) => one.id == two.id,
            (Self::Person(one), Self::Person(two)) => one.room == two.room && one.id == two.id,
            (one, two) => one == two,
        }
    }
}
