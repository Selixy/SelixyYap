use std::rc::Rc;

use gpui::{Context, Entity, ListAlignment, ListState, Task, px};
use selixyyap_chat::{ChatContext, ChatEvent, Pictures, Selection, Surface};
use selixyyap_gpui_session::Session;

use super::report::Seen;
use crate::{
    conversation::common::Paint,
    timeline::model::{Marks, Row},
};

const OVERDRAW: f32 = 400.0;

pub(crate) struct Timeline {
    pub(in crate::timeline) session: Entity<Session>,
    pub(in crate::timeline) list: ListState,
    pub(in crate::timeline) rows: Rc<[Row]>,
    pub(in crate::timeline) marks: Rc<Marks>,
    pub(in crate::timeline) to_present: bool,
    pub(in crate::timeline) shown_top: usize,
    pub(super) paint: Paint,
    pub(super) pictures: Pictures,
    pub(super) context: Option<ChatContext>,
    pub(super) jumped: Option<(String, u64)>,
    pub(super) unread_jumped: u64,
    pub(super) seen: Option<Seen>,
    pub(in crate::timeline) pending: Option<Task<()>>,
    pub(in crate::timeline) select: Selection,
}

impl Timeline {
    pub(crate) fn new(session: Entity<Session>, cx: &mut Context<'_, Self>) -> Self {
        let list = ListState::new(0, ListAlignment::Bottom, px(OVERDRAW));
        let this = cx.weak_entity();
        list.set_scroll_handler(move |event, _, cx| {
            let seen = Seen::scrolled(event);
            this.update(cx, |timeline, cx| timeline.report(seen, cx))
                .ok();
        });
        cx.observe(&session, Self::sync).detach();
        let mut timeline = Self {
            pictures: Session::chat(&session, Surface::Timeline, cx).pictures,
            session: session.clone(),
            list,
            rows: Rc::new([]),
            marks: Rc::default(),
            to_present: false,
            shown_top: usize::MAX,
            paint: Paint::default(),
            context: None,
            jumped: None,
            unread_jumped: 0,
            seen: None,
            pending: None,
            select: Selection::new(cx.focus_handle()),
        };
        timeline.sync(session, cx);
        timeline
    }

    pub(in crate::timeline) fn chat(&mut self, cx: &mut Context<'_, Self>) -> ChatContext {
        if let Some(context) = &self.context {
            return context.clone();
        }
        let mut context = Session::chat(&self.session, Surface::Timeline, cx);
        let forward = context.handler.clone();
        let this = cx.weak_entity();
        context.handler = Rc::new(move |event, window, cx| {
            forward(event, window, cx);
            if matches!(event, ChatEvent::Reveal { .. }) {
                this.update(cx, |timeline, cx| {
                    timeline.context = None;
                    cx.notify();
                })
                .ok();
            }
        });
        let context = context.selectable(self.select.clone());
        self.context = Some(context.clone());
        context
    }
}
