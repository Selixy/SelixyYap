use std::rc::Rc;

use gpui::{App, SharedString};

#[derive(Clone)]
pub enum TextMenuEntry {
    Check {
        label: SharedString,
        checked: bool,
        toggle: Rc<dyn Fn(&mut App)>,
    },
    Link {
        label: SharedString,
        open: Rc<dyn Fn(&mut App)>,
    },
    Submenu {
        label: SharedString,
        entries: Vec<TextMenuEntry>,
    },
}

pub type TextMenuGroups = Vec<Vec<TextMenuEntry>>;

#[derive(Clone)]
pub struct TextMenu {
    pub cut: SharedString,
    pub copy: SharedString,
    pub paste: SharedString,
    pub paste_plain: SharedString,
    pub groups: Rc<dyn Fn(&App) -> TextMenuGroups>,
}
