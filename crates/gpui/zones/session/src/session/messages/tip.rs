use std::time::Duration;

use gpui::{Context, Task};
use selixyyap_core::application::Action;

use crate::session::Session;

const SHOW_AFTER: Duration = Duration::from_millis(500);
const HIDE_AFTER: Duration = Duration::from_millis(200);

#[derive(Default)]
pub struct TipTimers {
    show: Option<Task<()>>,
    hide: Option<Task<()>>,
}

impl Session {
    pub(super) fn hover_reaction(
        &mut self,
        hovered: Option<(String, String)>,
        cx: &mut Context<'_, Self>,
    ) {
        let shown = self.state().hovered_reaction.as_ref() == hovered.as_ref();
        match hovered {
            Some(_) if shown => self.tips.hide = None,
            Some(target) => self.tips.show = Some(self.later(SHOW_AFTER, Some(target), cx)),
            None => {
                self.tips.show = None;
                if self.state().hovered_reaction.is_some() {
                    self.tips.hide = Some(self.later(HIDE_AFTER, None, cx));
                }
            }
        }
    }

    fn later(
        &self,
        delay: Duration,
        hovered: Option<(String, String)>,
        cx: &mut Context<'_, Self>,
    ) -> Task<()> {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            this.update(cx, |session, cx| {
                session.dispatch(Action::HoverReaction(hovered), cx);
            })
            .ok();
        })
    }
}
