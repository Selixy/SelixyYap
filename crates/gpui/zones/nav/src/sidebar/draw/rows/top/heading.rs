// La ligne « Messages privés » avec son bouton « + ».

use gpui::{AnyElement, App, Entity, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, Separator, color, metrics, theme};
use selixyyap_gpui_session::Session;

use crate::common::dispatch;

const DIVIDER_MARGIN: f32 = 12.0;
const HEADING_HEIGHT: f32 = 24.0;

fn action(id: &'static str, icon: Icon, label: &'static str) -> IconButton {
    IconButton::new(id, icon)
        .size(ButtonSize::Xs)
        .plain()
        .tooltip(label)
}

pub(crate) fn dm_heading(session: &Entity<Session>, cx: &App) -> AnyElement {
    let session = session.clone();
    let colors = theme(cx);
    let new =
        action("new-dm-btn", Icon::Plus, tr("common.new_message")).on_click(move |_, _, cx| {
            dispatch(&session, Action::OpenNewDm, cx);
        });
    let heading = div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(HEADING_HEIGHT))
        .pb(px(metrics::SPACE_XXS))
        .pl(px(metrics::SPACE_MD))
        .pr(px(metrics::SPACE_XXS + metrics::SCROLLBAR_WIDTH))
        .child(
            div()
                .mt(px(metrics::SMALL_TEXT_DROP))
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(colors.muted))
                .child(tr("common.direct_messages_2")),
        )
        .child(new);
    div()
        .child(
            Separator::horizontal()
                .bg(color(colors.outline))
                .mx(px(metrics::SPACE_XS))
                .my(px(DIVIDER_MARGIN)),
        )
        .child(heading)
        .into_any_element()
}
