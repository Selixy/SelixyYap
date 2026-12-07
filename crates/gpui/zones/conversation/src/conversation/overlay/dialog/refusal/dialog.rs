use gpui::{
    App, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    deferred, div,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Button, Modal, ModalSize};
use selixyyap_gpui_session::Session;

const LAYER: usize = 1;

pub(crate) struct VoteRefused {
    session: Entity<Session>,
}

impl VoteRefused {
    pub(crate) fn new(session: Entity<Session>, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        Self { session }
    }

    fn dismiss(session: &Entity<Session>, cx: &mut App) {
        session.update(cx, |session, cx| {
            session.dispatch(Action::DismissVoteRefusal, cx);
        });
    }
}

impl Render for VoteRefused {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let Some(refusal) = self.session.read(cx).state().vote_refused.clone() else {
            return div();
        };
        Session::sync_later(&self.session, window);
        let reason: SharedString = refusal
            .reason
            .map_or_else(|| tr("polls.unexpected_error").into(), Into::into);
        let (pressed, dismissed) = (self.session.clone(), self.session.clone());
        let okay = Button::new("vote-refused-okay", tr("channel_settings.okay"))
            .flex_1()
            .on_click(move |_, _, cx| Self::dismiss(&pressed, cx));
        let modal = Modal::new("vote-refused")
            .size(ModalSize::Alert)
            .title(tr("polls.vote_failed"))
            .subtitle(reason)
            .on_dismiss(move |_, cx| Self::dismiss(&dismissed, cx))
            .footer(okay);
        div().child(deferred(modal).with_priority(LAYER))
    }
}
