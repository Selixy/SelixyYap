use gpui::{
    App, BoxShadow, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, black, div, point, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use super::since::since;
use crate::{conversation::common::sends, timeline::Timeline};

fn shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: black().opacity(metrics::NEW_MESSAGES_BAR_SHADOW_OPACITY),
        offset: point(px(0.), px(metrics::NEW_MESSAGES_BAR_SHADOW_DROP)),
        blur_radius: px(0.),
        spread_radius: px(0.),
    }]
}

impl Timeline {
    fn unread_index(&self, top: usize) -> Option<Option<usize>> {
        let marks = &self.marks;
        let first = marks.first_unread.as_deref().filter(|_| !marks.caught_up)?;
        let found = self.rows.iter().position(|row| row.message.item == first);
        (!found.is_some_and(|index| index >= top)).then_some(found)
    }

    pub(in crate::timeline) fn watch_unread(&mut self, top: usize, cx: &mut Context<'_, Self>) {
        let above = self.unread_index(top).is_some();
        if std::mem::replace(&mut self.unread_above, above) != above {
            cx.notify();
        }
    }

    fn unread_text(&self, twelve_hour: bool) -> Option<String> {
        let found = self.unread_index(self.list.logical_scroll_top().item_ix)?;
        let marks = &self.marks;
        let count = self.rows.len() - found.unwrap_or(0);
        let more = marks.detached || found.is_none();
        let count = match (more, count) {
            (true, _) => tr("timeline.view.more_new_messages").replace("{}", &count.to_string()),
            (false, 1) => tr("timeline.view.new_message").replace("{}", "1"),
            _ => tr("timeline.view.new_messages").replace("{}", &count.to_string()),
        };
        Some(match found {
            Some(index) => since(count, self.rows[index].message.timestamp, twelve_hour),
            None => count,
        })
    }

    pub(in crate::timeline) fn unread_bar(
        &self,
        twelve_hour: bool,
        cx: &App,
    ) -> Option<impl IntoElement + use<>> {
        let text = self.unread_text(twelve_hour)?;
        let room = self.marks.room.clone()?;
        let session = self.session.clone();
        let theme = theme(cx);
        let jump = div()
            .id("new-messages-jump")
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .pl(px(metrics::SPACE_XXS))
            .pr(px(metrics::SPACE_SM))
            .cursor_pointer()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .on_click(sends(&session, || Action::JumpToUnread))
            .child(text);
        let read = div()
            .id("new-messages-read")
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .px(px(metrics::SPACE_XS))
            .py(px(metrics::SPACE_XXS))
            .rounded(px(metrics::RADIUS_SM))
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(|style| style.bg(color(theme.button_default_hover)))
            .on_click(sends(&session, move || Action::MarkRead(room.clone())))
            .child(tr("place_menus.mark_as_read"))
            .child(
                Glyph::new(Icon::ChatCheck)
                    .size(metrics::ICON_SMALL)
                    .color(color(theme.on_accent)),
            );
        Some(
            div()
                .id("new-messages-bar")
                .occlude()
                .absolute()
                .top_0()
                .left(px(metrics::SPACE_XS))
                .right(px(metrics::SPACE_MD))
                .h(px(metrics::NEW_MESSAGES_BAR_HEIGHT))
                .flex()
                .items_center()
                .px(px(metrics::SPACE_MD))
                .rounded_b(px(metrics::RADIUS_SM))
                .bg(color(theme.accent))
                .shadow(shadow())
                .text_color(color(theme.on_accent))
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .child(jump)
                .child(read),
        )
    }
}
