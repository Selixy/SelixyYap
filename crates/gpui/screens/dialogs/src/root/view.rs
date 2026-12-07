use gpui::{
    AnyView, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div,
};
use selixyyap_gpui_session::Session;

use super::{keys::bind, toast::Toast};
use crate::{
    common::{Dialog, Host},
    modals::{
        Accounts, ActivityAbout, Bot, Channel, CreateEvent, Direct, EndPoll, Event, Forward,
        GiftOffering, Invite, Join, Leave, Mfa, MoveSync, NewPost, NewThread, PersonAsked, Poll,
        Reactions, Select, ServerPrivacy, Switcher, Unfriend,
    },
};

pub struct Dialogs {
    layers: Vec<AnyView>,
}

fn layer<D: Dialog>(
    session: &Entity<Session>,
    window: &mut Window,
    cx: &mut Context<'_, Dialogs>,
) -> AnyView {
    let session = session.clone();
    cx.new(|cx| Host::<D>::new(session, window, cx)).into()
}

impl Dialogs {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        bind(&session, cx);
        let toast = cx.new(|cx| Toast::new(session.clone(), cx));
        let layers = vec![
            layer::<Invite>(&session, window, cx),
            layer::<Join>(&session, window, cx),
            layer::<Channel>(&session, window, cx),
            layer::<Leave>(&session, window, cx),
            layer::<MoveSync>(&session, window, cx),
            layer::<Unfriend>(&session, window, cx),
            layer::<PersonAsked>(&session, window, cx),
            layer::<ServerPrivacy>(&session, window, cx),
            layer::<CreateEvent>(&session, window, cx),
            layer::<NewThread>(&session, window, cx),
            layer::<NewPost>(&session, window, cx),
            layer::<Poll>(&session, window, cx),
            layer::<GiftOffering>(&session, window, cx),
            layer::<Forward>(&session, window, cx),
            layer::<Event>(&session, window, cx),
            layer::<EndPoll>(&session, window, cx),
            layer::<Switcher>(&session, window, cx),
            layer::<Direct>(&session, window, cx),
            layer::<Bot>(&session, window, cx),
            layer::<Select>(&session, window, cx),
            layer::<Mfa>(&session, window, cx),
            layer::<Reactions>(&session, window, cx),
            layer::<Accounts>(&session, window, cx),
            layer::<ActivityAbout>(&session, window, cx),
            toast.into(),
        ];
        Self { layers }
    }
}

impl Render for Dialogs {
    fn render(&mut self, _: &mut Window, _: &mut Context<'_, Self>) -> impl IntoElement {
        div().absolute().children(self.layers.clone())
    }
}
