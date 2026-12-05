use gpui::{
    Context, Entity, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{ButtonSize, Glyph, Icon, IconButton, color, metrics, theme};
use selixyyap_gpui_session::Session;

use crate::common::{signed_in, words};

pub struct Notices {
    session: Entity<Session>,
}

impl Notices {
    pub fn new(session: Entity<Session>, _window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        Self { session }
    }
}

impl Render for Notices {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let state = self.session.read(cx).state();
        let notice = state.notice.clone().filter(|_| signed_in(state));
        let Some(notice) = notice else {
            return div();
        };
        let colors = theme(cx);
        let session = self.session.clone();
        let dismiss = IconButton::new("notice-dismiss", Icon::X)
            .size(ButtonSize::Xs)
            .plain()
            .tooltip(tr("common.dismiss"))
            .on_click(move |_, _, cx| {
                session.update(cx, |session, cx| {
                    session.dispatch(Action::DismissNotice, cx);
                });
            });
        div()
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .gap(px(metrics::SPACE_XS))
            .px(px(metrics::SPACE_MD))
            .py(px(metrics::SPACE_XXS))
            .bg(color(colors.raised))
            .font_weight(FontWeight::MEDIUM)
            .child(
                Glyph::new(Icon::TriangleAlert)
                    .size(metrics::ICON_SMALL)
                    .color(color(colors.accent)),
            )
            .child(words(notice, metrics::SMALL_TEXT_SIZE, color(colors.secondary)).flex_1())
            .child(dismiss)
    }
}
