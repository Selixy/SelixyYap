use gpui::{App, Div, FontWeight, ParentElement, Styled, div, px};
use selixyyap_chat_core::ChatEvent;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{color, metrics, theme};

use crate::{
    common::*,
    message::row::{Message, starts},
};

pub(crate) fn blocked(view: &Message, cx: &App) -> Div {
    let theme = theme(cx);
    let event = ChatEvent::Reveal {
        item: view.message.item.clone(),
        index: BLOCKED_REVEAL,
    };
    let show = pressable("show-blocked", &view.ctx, event)
        .text_color(color(theme.link))
        .child(tr("message.show_it"));
    let hidden = div().italic().child(tr("message.blocked_message"));
    let mut content = column()
        .w_full()
        .pl(px(metrics::MESSAGE_CONTENT_LEFT))
        .pr(px(metrics::MESSAGE_END_PADDING))
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::LINE_HEIGHT))
        .text_color(color(theme.muted));
    if starts(view) {
        let who = div()
            .font_weight(FontWeight::MEDIUM)
            .child(tr("message.blocked_user"));
        content = content.child(who);
    }
    content.child(line().child(hidden).child(show))
}
