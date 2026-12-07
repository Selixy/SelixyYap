use std::rc::Rc;

use gpui::{AnyView, Context, Entity, ListAlignment, ListOffset, ListState, Pixels, Task, px};
use selixyyap_chat::{ChatContext, ChatEvent, Pictures, Selection, Surface};
use selixyyap_gpui_session::Session;

use super::{report::Seen, sync::Spring};
use crate::{
    conversation::common::Paint,
    timeline::model::{Marks, Row},
};

const OVERDRAW: f32 = 400.0;

pub(super) struct Anchor {
    pub(super) item: String,
    pub(super) top: ListOffset,
    pub(super) tried: Option<Pixels>,
    pub(super) glide: Option<Spring>,
}

pub(crate) struct Timeline {
    pub(in crate::timeline) session: Entity<Session>,
    pub(in crate::timeline) list: ListState,
    pub(in crate::timeline) rows: Rc<[Row]>,
    pub(in crate::timeline) marks: Rc<Marks>,
    pub(in crate::timeline) to_present: bool,
    pub(in crate::timeline) shown_top: usize,
    pub(in crate::timeline) unread_above: bool,
    pub(in crate::timeline) paint: Paint,
    pub(super) pictures: Pictures,
    pub(super) context: Option<ChatContext>,
    pub(super) jumped: Option<(String, u64)>,
    pub(in crate::timeline) flash: Option<(String, u64)>,
    pub(super) flash_end: Option<Task<()>>,
    pub(super) anchor: Option<Anchor>,
    pub(super) reply_from: Option<String>,
    pub(in crate::timeline) return_to: Option<String>,
    pub(super) unread_jumped: u64,
    pub(super) seen: Option<Seen>,
    pub(in crate::timeline) pending: Option<Task<()>>,
    pub(in crate::timeline) select: Selection,
    pub(crate) editor: Option<AnyView>,
}

impl Timeline {
    pub(crate) fn new(session: Entity<Session>, cx: &mut Context<'_, Self>) -> Self {
        let list = ListState::new(0, ListAlignment::Bottom, px(OVERDRAW));
        let this = cx.weak_entity();
        list.set_scroll_handler(move |event, _, cx| {
            let seen = Seen::scrolled(event);
            let top = event.visible_range.start;
            this.update(cx, |timeline, cx| {
                timeline.report(seen, cx);
                timeline.watch_unread(top, cx);
            })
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
            unread_above: false,
            paint: Paint::default(),
            context: None,
            jumped: None,
            flash: None,
            flash_end: None,
            anchor: None,
            reply_from: None,
            return_to: None,
            unread_jumped: 0,
            seen: None,
            pending: None,
            select: Selection::new(cx.focus_handle()),
            editor: None,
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
            if let ChatEvent::ReplyJump { from, .. } = event {
                this.update(cx, |timeline, _| timeline.reply_from = Some(from.clone()))
                    .ok();
            }
            forward(event, window, cx);
            if event.changes_view() {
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
