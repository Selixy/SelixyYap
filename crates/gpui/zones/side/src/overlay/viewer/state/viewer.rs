use std::{cell::Cell, rc::Rc};

use gpui::{Bounds, Context, Entity, Pixels, Task, Window};
use selixyyap_gpui_session::Session;

use crate::overlay::{
    Hold,
    viewer::media::{Texture, Zoom},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::overlay::viewer) enum Kind {
    Picture,
    Video,
    Voice,
    File,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::overlay::viewer) struct Shown {
    pub item: String,
    pub index: usize,
    pub kind: Kind,
}

pub struct Viewer {
    pub(in crate::overlay::viewer) session: Entity<Session>,
    pub(in crate::overlay::viewer) shown: Option<Shown>,
    pub(in crate::overlay::viewer) hold: Hold,
    pub(in crate::overlay::viewer) zoom: Zoom,
    pub(in crate::overlay::viewer) fitted: (f32, f32),
    pub(in crate::overlay::viewer) dismiss: bool,
    pub(in crate::overlay::viewer) menu: bool,
    pub(in crate::overlay::viewer) texture: Texture,
    pub(in crate::overlay::viewer) thumbs: Vec<Texture>,
    pub(in crate::overlay::viewer) watch: Option<Task<()>>,
    pub(in crate::overlay::viewer) time: u64,
    pub(in crate::overlay::viewer) track: Rc<Cell<Bounds<Pixels>>>,
}

impl Viewer {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.subscribe_in(&session, window, Self::heard).detach();
        cx.observe_in(&session, window, Self::sync).detach();
        Self {
            session,
            shown: None,
            hold: Hold::new(cx),
            zoom: Zoom::closed(false),
            fitted: (0.0, 0.0),
            dismiss: false,
            menu: false,
            texture: Texture::default(),
            thumbs: Vec::new(),
            watch: None,
            time: 0,
            track: Rc::default(),
        }
    }
}
