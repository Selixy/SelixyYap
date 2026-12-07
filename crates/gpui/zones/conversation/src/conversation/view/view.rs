use gpui::{
    AnyView, AppContext, Context, Entity, IntoElement, ParentElement, Render, StyleRefinement,
    Styled, Window, div, px,
};
use selixyyap_gpui_kit::{Level, ground, metrics, theme};
use selixyyap_gpui_session::Session;

use crate::{
    composer::Composer,
    conversation::overlay::{AnchoredMenu, ConfirmDelete, MessageMenu, Picker, VoteRefused},
    header::{Header, HeaderAnchors},
    timeline::Timeline,
};

use super::wiring::{react_from_messages, wire};

pub struct Conversation {
    session: Entity<Session>,
    header: Entity<Header>,
    timeline: Entity<Timeline>,
    composer: Entity<Composer>,
    menu: Entity<MessageMenu>,
    anchored: Entity<AnchoredMenu>,
    picker: Entity<Picker>,
    confirm: Entity<ConfirmDelete>,
    refused: Entity<VoteRefused>,
    beside: Vec<AnyView>,
    editor: AnyView,
}

impl Conversation {
    pub fn new(
        session: Entity<Session>,
        anchors: HeaderAnchors,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let header = cx.new(|cx| Header::new(session.clone(), anchors, cx));
        cx.subscribe(&header, |_, _, event, cx| cx.emit(*event))
            .detach();
        let composer = cx.new(|cx| Composer::new(session.clone(), window, cx));
        let menu = cx.new(|cx| MessageMenu::new(session.clone(), window, cx));
        let anchored = cx.new(|cx| AnchoredMenu::new(session.clone(), window, cx));
        let picker = cx.new(|cx| Picker::new(session.clone(), window, cx));
        let editor = cx.new(|cx| Composer::inline(session.clone(), window, cx));
        wire((&composer, &editor), &menu, &picker, window, cx);
        let timeline = cx.new(|cx| Timeline::new(session.clone(), cx));
        timeline.update(cx, |timeline, _| {
            timeline.editor = Some(editor.clone().into())
        });
        react_from_messages(&session, &picker, window, cx);
        Self {
            session: session.clone(),
            header,
            timeline,
            composer,
            menu,
            anchored,
            picker,
            refused: cx.new(|cx| VoteRefused::new(session.clone(), cx)),
            confirm: cx.new(|cx| ConfirmDelete::new(session, window, cx)),
            beside: Vec::new(),
            editor: editor.into(),
        }
    }

    pub fn editor(&self) -> AnyView {
        self.editor.clone()
    }

    pub fn set_beside(&mut self, panels: Vec<AnyView>) {
        self.beside = panels;
    }
}

impl Render for Conversation {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let bar = StyleRefinement::default()
            .flex_none()
            .w_full()
            .h(px(metrics::HEADER_HEIGHT));
        let body = StyleRefinement::default().flex_1().w_full().min_h_0();
        let talk = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(AnyView::from(self.timeline.clone()).cached(body))
            .child(self.composer.clone());
        let forum = self.session.read(cx).state().forum().is_some();
        let talk = (!forum).then_some(talk);
        let below = div()
            .flex()
            .flex_1()
            .w_full()
            .min_h_0()
            .children(talk)
            .children(self.beside.clone());
        ground(cx, Level::Chat, theme(cx).chat)
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(AnyView::from(self.header.clone()).cached(bar))
            .child(below)
            .child(self.picker.clone())
            .child(self.menu.clone())
            .child(self.anchored.clone())
            .child(self.confirm.clone())
            .child(self.refused.clone())
    }
}
