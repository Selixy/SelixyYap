use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

use gpui::{App, Window};
use selixyyap_core::application::DEFAULT_REACTIONS;
use selixyyap_layout::Clock;

use super::{Place, PollPick};
use crate::{ChatEvent, Pictures, Selection};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    #[default]
    Cozy,
    Compact,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Surface {
    #[default]
    Timeline,
    Thread,
    Search,
    Pins,
    Inbox,
    Preview,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReactionHover {
    pub item: String,
    pub key: String,
    pub names: Vec<String>,
    pub count: usize,
}

pub type Handler = Rc<dyn Fn(&ChatEvent, &mut Window, &mut App)>;
pub type Places = Rc<dyn Fn(&str) -> Option<selixyyap_markdown::Placed>>;
pub type Quick = Rc<Vec<String>>;
pub type Revealed = Rc<HashSet<(String, usize)>>;
pub type Starred = Rc<HashSet<String>>;
pub type Picks = Rc<HashMap<String, PollPick>>;

#[derive(Clone)]
pub struct ChatContext {
    pub density: Density,
    pub surface: Surface,
    pub pictures: Pictures,
    pub revealed: Revealed,
    pub picks: Picks,
    pub starred: Starred,
    pub places: Places,
    pub quick: Quick,
    pub clock: Clock,
    pub handler: Handler,
    pub hover: Option<Rc<ReactionHover>>,
    pub reduced_motion: bool,
    pub found: Option<Rc<str>>,
    pub(super) select: Option<Selection>,
    pub(super) place: Option<Rc<Place>>,
}

impl ChatContext {
    pub fn new(pictures: Pictures, handler: Handler) -> Self {
        Self {
            density: Density::default(),
            surface: Surface::default(),
            pictures,
            revealed: Rc::default(),
            picks: Rc::default(),
            starred: Rc::default(),
            places: Rc::new(|_| None),
            quick: Rc::new(DEFAULT_REACTIONS.map(str::to_owned).to_vec()),
            clock: Clock::default(),
            handler,
            hover: None,
            reduced_motion: false,
            found: None,
            select: None,
            place: None,
        }
    }

    pub fn on(&self, surface: Surface) -> Self {
        Self {
            surface,
            ..self.clone()
        }
    }

    pub fn is_revealed(&self, item: &str, index: usize) -> bool {
        self.revealed.contains(&(item.to_owned(), index))
    }

    pub fn emit(&self, event: &ChatEvent, window: &mut Window, cx: &mut App) {
        (self.handler)(event, window, cx);
    }
}
