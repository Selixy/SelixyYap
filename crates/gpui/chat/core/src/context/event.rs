use gpui::{Corner, Pixels, Point};
use selixyyap_core::{emoji::card, mention, spoiler};
use selixyyap_markdown::{AUTHOR_LINK, JUMP_LINK, PINS_LINK};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileMenu {
    Friend,
    Request,
    More,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatEvent {
    Url(String),
    Person(String),
    PersonMenu {
        user: String,
        position: Point<Pixels>,
    },
    ProfileMenu {
        user: String,
        menu: ProfileMenu,
        corner: Point<Pixels>,
    },
    BellMenu {
        room: String,
        position: Point<Pixels>,
    },
    Role(String),
    Channel(String),
    Everyone,
    Emoji(card::Target),
    Reveal {
        item: String,
        index: usize,
    },
    Jump(String),
    ReplyJump {
        item: String,
        from: String,
    },
    Pins,
    Thread(String),
    React {
        item: String,
        key: String,
    },
    Reply(String),
    CancelSend(String),
    Vote {
        item: String,
        answer: u64,
    },
    Unvote(String),
    Attachment {
        item: String,
        index: usize,
    },
    Menu {
        item: String,
        position: Point<Pixels>,
    },
    AddReaction {
        item: String,
        position: Point<Pixels>,
        anchor: Corner,
    },
    HoverReaction(Option<(String, String)>),
    ShowReactions {
        item: String,
        key: String,
    },
}

impl ChatEvent {
    pub fn of_link(link: &str) -> Self {
        if let Some((item, index)) = spoiler::target(link) {
            return Self::Reveal {
                item: item.to_owned(),
                index,
            };
        }
        if let Some(target) = mention::target(link) {
            return Self::of_mention(target);
        }
        if let Some(target) = card::target(link) {
            return Self::Emoji(target);
        }
        if let Some(person) = link.strip_prefix(AUTHOR_LINK) {
            return Self::Person(person.to_owned());
        }
        if let Some(item) = link.strip_prefix(JUMP_LINK) {
            return Self::Jump(item.to_owned());
        }
        if link == PINS_LINK {
            return Self::Pins;
        }
        Self::Url(link.to_owned())
    }

    fn of_mention(target: mention::Target) -> Self {
        match target {
            mention::Target::User(id) => Self::Person(id),
            mention::Target::Role(id) => Self::Role(id),
            mention::Target::Channel(id) => Self::Channel(id),
            mention::Target::Everyone => Self::Everyone,
        }
    }
}
