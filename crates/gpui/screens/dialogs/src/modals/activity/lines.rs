use gpui::{AnyElement, App, Entity, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::links::{learn_more_link, privacy_link};
use crate::common::{note, stack};

fn line(icon: Icon, content: AnyElement, cx: &App) -> AnyElement {
    div()
        .flex()
        .items_start()
        .gap(px(metrics::SPACE_SM))
        .child(
            Glyph::new(icon)
                .size(metrics::ICON_MEDIUM)
                .color(color(theme(cx).muted)),
        )
        .child(
            div()
                .pt(px(metrics::ACTIVITY_ABOUT_TEXT_TOP))
                .child(content),
        )
        .into_any_element()
}

fn text(words: &'static str, cx: &App) -> AnyElement {
    note(tr(words), cx)
        .font_weight(FontWeight::MEDIUM)
        .into_any_element()
}

fn privacy(session: &Entity<Session>, cx: &App) -> AnyElement {
    note(tr("members.manage_your"), cx)
        .flex()
        .font_weight(FontWeight::MEDIUM)
        .child(privacy_link(session, cx))
        .child(tr("members.or"))
        .child(learn_more_link(cx))
        .into_any_element()
}

fn lines(session: &Entity<Session>, cx: &App) -> AnyElement {
    stack()
        .gap(px(metrics::ACTIVITY_ABOUT_LINE_GAP))
        .child(line(
            Icon::Friends,
            text("members.see_the_activity_of_people_you_talk_to_m", cx),
            cx,
        ))
        .child(line(
            Icon::MessageCircle,
            text("members.spark_a_conversation_with_a_reply_or_emo", cx),
            cx,
        ))
        .child(line(
            Icon::UserCircle,
            text("members.view_and_delete_your_past_activity_from", cx),
            cx,
        ))
        .child(line(Icon::Settings, privacy(session, cx), cx))
        .into_any_element()
}

pub(super) fn what_you_can_do(session: &Entity<Session>, cx: &App) -> AnyElement {
    stack()
        .gap(px(metrics::SPACE_MD))
        .pb(px(metrics::ACTIVITY_ABOUT_BOTTOM))
        .child(
            note(tr("members.what_you_can_do"), cx)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(theme(cx).text)),
        )
        .child(lines(session, cx))
        .into_any_element()
}
