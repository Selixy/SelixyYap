use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{color, metrics, theme};
use selixyyap_gpui_words::WordBubble;

use super::bar::{BOX_PADDING, boxed};
use crate::composer::{Composer, view::buttons::buttons};

impl Composer {
    fn edit_link(
        key: &'static str,
        action: fn() -> Action,
        cx: &Context<'_, Self>,
    ) -> impl IntoElement + use<> {
        let click = cx.listener(move |composer, _, _, cx| {
            composer
                .session
                .update(cx, |session, cx| session.dispatch(action(), cx));
        });
        div()
            .id(SharedString::from(key))
            .cursor_pointer()
            .text_color(color(theme(cx).link))
            .hover(|style| style.underline())
            .on_click(click)
            .child(tr(key))
    }

    fn operations(cx: &Context<'_, Self>) -> impl IntoElement + use<> {
        div()
            .flex()
            .py(px(metrics::EDIT_OPERATIONS_PADDING))
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TIME_TEXT_SIZE))
            .text_color(color(theme(cx).text))
            .whitespace_nowrap()
            .child(tr("message_edit.escape_to"))
            .child(Self::edit_link(
                "message_edit.cancel",
                || Action::CancelEdit,
                cx,
            ))
            .child(tr("message_edit.enter_to"))
            .child(Self::edit_link(
                "message_edit.save",
                || Action::SaveEdit,
                cx,
            ))
    }

    pub(super) fn editor(&self, cx: &Context<'_, Self>) -> impl IntoElement + use<> {
        let field = Self::keyed(WordBubble::keyed(&self.words, div(), cx), cx)
            .flex_1()
            .min_w_0()
            .pl(px(metrics::EDIT_FIELD_LEFT))
            .pr(px(metrics::EDIT_FIELD_RIGHT))
            .py(px(BOX_PADDING))
            .text_color(color(theme(cx).text))
            .text_size(px(metrics::TEXT_SIZE))
            .line_height(px(metrics::LINE_HEIGHT))
            .child(self.input.clone());
        let line = div()
            .flex()
            .items_start()
            .w_full()
            .child(field)
            .child(buttons(self, cx));
        div()
            .flex()
            .flex_col()
            .w_full()
            .pt(px(metrics::SPACE_XS))
            .child(self.suggest.clone())
            .child(boxed(cx).child(line))
            .child(Self::operations(cx))
    }
}
