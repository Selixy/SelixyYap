use gpui::{App, Context, Entity, ParentElement, ScrollHandle, Window, px};
use selixyyap_chat::Surface;
use selixyyap_core::application::{Action, Application};
use selixyyap_gpui_session::Session;

use super::{body::body, columns::head};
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
        let body = body(&window, &self.scroll, session, &chat, cx);
        head(session.read(cx).state(), &window).child(stack().child(body))
    }
}
