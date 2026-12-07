// Discord's passing confirmation, centred under the top of the window, gone by itself.
// Placed as `.top_W6gbBa` of the web client: 8 px down, centred.
use std::time::Duration;

use gpui::{
    Context, Entity, FontWeight, IntoElement, ParentElement, Render, Styled, Task, Window, div, px,
};
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::{Glyph, Icon, color, floating_shadow, metrics, theme};
use selixyyap_gpui_session::Session;

const SHOWN_FOR: Duration = Duration::from_secs(3);

pub(super) struct Toast {
    session: Entity<Session>,
    shown: Option<String>,
    leaving: Option<Task<()>>,
}

impl Toast {
    pub(super) fn new(session: Entity<Session>, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, Self::follow).detach();
        Self {
            session,
            shown: None,
            leaving: None,
        }
    }

    fn follow(&mut self, session: Entity<Session>, cx: &mut Context<'_, Self>) {
        let wanted = &session.read(cx).state().toast;
        if *wanted == self.shown {
            return;
        }
        self.shown = wanted.clone();
        self.leaving = self.shown.is_some().then(|| {
            cx.spawn(async move |toast, cx| {
                cx.background_executor().timer(SHOWN_FOR).await;
                toast
                    .update(cx, |toast, cx| {
                        toast.session.update(cx, |session, cx| {
                            session.dispatch(Action::DismissToast, cx);
                        });
                    })
                    .ok();
            })
        });
        cx.notify();
    }
}

impl Render for Toast {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let Some(words) = self.shown.clone() else {
            return div();
        };
        let theme = theme(cx);
        let card = div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .p(px(metrics::SPACE_SM))
            .rounded(px(metrics::RADIUS_SM))
            .bg(color(theme.tooltip))
            .shadow(floating_shadow())
            .text_color(color(theme.text))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .child(
                Glyph::new(Icon::CircleCheckFilled)
                    .size(metrics::ICON)
                    .color(color(theme.live)),
            )
            .child(words);
        div()
            .absolute()
            .top(px(metrics::SPACE_XS))
            .w(window.viewport_size().width)
            .flex()
            .justify_center()
            .child(card)
    }
}
