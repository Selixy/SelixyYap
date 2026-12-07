use std::{ops::Range, rc::Rc};

use gpui::{
    AnyView, AppContext, Context, Entity, FocusHandle, ListAlignment, ListState, Task, Window, px,
};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;
use selixyyap_gpui_words::WordBubble;

use crate::threads::panel::rows::Row;

const OVERDRAW: f32 = 400.0;
const LINES: usize = 6;

pub struct ThreadPanel {
    pub(in crate::threads::panel) session: Entity<Session>,
    pub(in crate::threads::panel) list: ListState,
    pub(in crate::threads::panel) rows: Rc<[Row]>,
    pub(in crate::threads::panel) room: Option<String>,
    pub(in crate::threads::panel) input: Entity<TextInput>,
    pub(in crate::threads::panel) focus: FocusHandle,
    pub(in crate::threads::panel) words: Entity<WordBubble>,
    pub(super) placeholder: String,
    pub(super) back: Option<FocusHandle>,
    pub(super) seen: Option<Range<usize>>,
    pub(super) pending: Option<Task<()>>,
    pub(in crate::threads::panel) editor: Option<AnyView>,
    pub(super) was_editing: bool,
}

impl ThreadPanel {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe_in(&session, window, Self::sync).detach();
        let menu = Session::text_menu(&session, false);
        let input = cx.new(|cx| {
            TextInput::new(cx)
                .multiline(LINES)
                .spelled()
                .formatting()
                .context_menu(menu)
        });
        cx.subscribe(&input, Self::typed).detach();
        let words = cx.new(|cx| WordBubble::new(session.clone(), input.clone(), |_| false, cx));
        let list = ListState::new(0, ListAlignment::Bottom, px(OVERDRAW));
        let this = cx.weak_entity();
        list.set_scroll_handler(move |event, _, cx| {
            let seen = event.visible_range.clone();
            let reported = this.update(cx, |panel, cx| panel.report(seen, cx));
            if let Err(error) = reported {
                tracing::debug!(%error, "the thread closed while it scrolled");
            }
        });
        let mut panel = Self {
            session: session.clone(),
            list,
            rows: Rc::new([]),
            room: None,
            input,
            words,
            focus: cx.focus_handle(),
            placeholder: String::new(),
            back: None,
            seen: None,
            pending: None,
            editor: None,
            was_editing: false,
        };
        panel.sync(session, window, cx);
        panel
    }
}
