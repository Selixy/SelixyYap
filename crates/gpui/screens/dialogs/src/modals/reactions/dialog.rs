use gpui::{
    App, Context, Entity, InteractiveElement, ParentElement, ScrollHandle, ScrollWheelEvent,
    Styled, Window, div, px,
};
use selixyyap_chat::Surface;
use selixyyap_core::{
    application::{Action, Application},
    i18n::tr,
};
use selixyyap_gpui_kit::{Scroller, metrics};
use selixyyap_gpui_session::Session;

use super::{people::people, tabs::tabs};
use crate::common::{Answer, Dialog, Host, Sheet, stack};

const NEAR_END: f32 = 160.0;

pub(crate) struct Reactions {
    scroll: ScrollHandle,
}

impl Reactions {
    fn near_end(&self) -> bool {
        let reach = self.scroll.max_offset().height + self.scroll.offset().y;
        reach > px(0.0) && reach < px(NEAR_END)
    }
}

impl Dialog for Reactions {
    type Key = (String, String);

    fn key(app: &Application) -> Option<Self::Key> {
        let shown = app.state.reactions.as_ref();
        shown.map(|shown| (shown.room.clone(), shown.item.clone()))
    }

    fn open(_: &Entity<Session>, _: &mut Window, _: &mut Context<'_, Host<Self>>) -> Self {
        Self {
            scroll: ScrollHandle::new(),
        }
    }

    fn answer(&mut self, answer: Answer, _: &Application, _: &App) -> Option<Action> {
        (answer == Answer::Dismiss).then_some(Action::CloseReactions)
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let state = session.read(cx).state();
        let Some(window) = state.reactions.clone() else {
            return Sheet::new("reactions");
        };
        if state.more_reactors() && !window.loading && self.near_end() {
            let this = cx.weak_entity();
            cx.defer(move |cx| {
                this.update(cx, |host, cx| host.send(Action::MoreReactors, cx))
                    .ok();
            });
        }
        let chat = Session::chat(session, Surface::Preview, cx);
        let list = Scroller::new("reactions-list")
            .track(&self.scroll)
            .h(px(metrics::REACTIONS_LIST_HEIGHT))
            .child(people(&window, &chat, cx));
        let watched = div()
            .on_scroll_wheel(cx.listener(|_, _: &ScrollWheelEvent, _, cx| cx.notify()))
            .child(list);
        let body = div()
            .flex()
            .gap(px(metrics::REACTIONS_GAP))
            .pt(px(metrics::REACTIONS_TOP))
            .child(tabs(&window, session, &chat, cx))
            .child(watched.flex_1());
        Sheet::new("reactions")
            .title(tr("reactions.reactions"))
            .child(stack().child(body))
    }
}
