use std::rc::Rc;

use gpui::{App, ClickEvent, ScrollAnchor, SharedString, Window};
use selixyyap_gpui_kit::Icon;

pub type Press = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub struct NavSubSection {
    pub id: &'static str,
    pub label: SharedString,
    pub selected: bool,
    pub press: Press,
}

pub struct NavSection {
    pub id: &'static str,
    pub label: SharedString,
    pub icon: Icon,
    pub selected: bool,
    pub danger: bool,
    pub press: Press,
    pub anchor: Option<ScrollAnchor>,
    pub subs: Vec<NavSubSection>,
}

pub struct NavGroup {
    pub title: Option<SharedString>,
    pub sections: Vec<NavSection>,
}
