use gpui::{
    AnyElement, ClickEvent, Context, Div, FontWeight, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, point, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{
    Button, ButtonKind, ButtonSize, Glyph, Icon, Menu, MenuItem, Popout, color, metrics, theme,
};

use super::Forum;
use crate::found::send;

const SORT_ID: &str = "forum-sort";

impl Forum {
    pub(super) fn post_button(
        &self,
        id: &'static str,
        label: &'static str,
        size: ButtonSize,
        kind: ButtonKind,
    ) -> Button {
        let start = send(&self.session, || Action::NewPost);
        Button::new(id, label)
            .kind(kind)
            .size(size)
            .on_click(move |_, window, cx| start(window, cx))
    }

    pub(super) fn search_card(&self, can_post: bool, cx: &Context<'_, Self>) -> Div {
        let theme = theme(cx);
        let button = can_post.then(|| {
            self.post_button(
                "forum-new-post",
                tr("forum.new_post"),
                ButtonSize::Sm,
                ButtonKind::Primary,
            )
            .icon(Icon::MessageCircle)
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .w_full()
            .h(px(metrics::FORUM_SEARCH_HEIGHT))
            .px(px(metrics::SPACE_SM))
            .rounded(px(metrics::RADIUS_MD))
            .border_1()
            .border_color(color(theme.outline_field))
            .bg(color(theme.field))
            .child(
                Glyph::new(Icon::Search)
                    .size(metrics::FORUM_SEARCH_ICON)
                    .color(color(theme.muted)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(metrics::FORUM_TEXT_SIZE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.query.input.clone()),
            )
            .children(button)
    }

    pub(super) fn sort_button(&self, cx: &mut Context<'_, Self>) -> impl IntoElement + use<> {
        let theme = theme(cx);
        let open = self.menu.is_some();
        let toggle = cx.listener(move |forum, _: &ClickEvent, window, cx| {
            let mouse = window.mouse_position();
            let at = point(
                mouse.x - px(metrics::FORUM_SORT_WIDTH / 2.0),
                mouse.y + px(metrics::BUTTON_SM / 2.0),
            );
            forum.menu = (!open).then_some(at);
            cx.notify();
        });
        div()
            .id(SORT_ID)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .w(px(metrics::FORUM_SORT_WIDTH))
            .h(px(metrics::BUTTON_SM))
            .px(px(metrics::SPACE_SM))
            .rounded(px(metrics::RADIUS_LG + metrics::SPACE_XS))
            .border_1()
            .border_color(color(theme.outline_field))
            .bg(color(theme.hover))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color(theme.secondary))
            .cursor_pointer()
            .hover(move |style| style.bg(color(theme.active)))
            .on_click(toggle)
            .child(Glyph::new(Icon::ArrowUpDown).size(metrics::ICON_SMALL))
            .child(div().flex_1().child(tr("forum.sort_and_view")))
            .child(Glyph::new(Icon::ChevronDown).size(metrics::ICON_MEDIUM))
    }

    pub(super) fn sort_menu(&self, cx: &mut Context<'_, Self>) -> Option<AnyElement> {
        let at = self.menu?;
        let by_creation = self.by_creation;
        let pick = |choice: Option<bool>| {
            let send = send(&self.session, move || Action::SortPosts(choice));
            move |_: &ClickEvent, window: &mut Window, cx: &mut gpui::App| send(window, cx)
        };
        let dismiss = cx.entity();
        let menu = Menu::new("forum-sort-menu")
            .group(tr("forum.sort_by"))
            .item(
                MenuItem::new("forum-sort-active", tr("forum.recently_active"))
                    .radio(!by_creation)
                    .on_click(pick(Some(false))),
            )
            .item(
                MenuItem::new("forum-sort-created", tr("forum.date_posted"))
                    .radio(by_creation)
                    .on_click(pick(Some(true))),
            )
            .separator()
            .item(
                MenuItem::new("forum-sort-reset", tr("forum.restore_default_settings"))
                    .on_click(pick(None)),
            )
            .on_dismiss(move |_, cx| {
                dismiss.update(cx, |forum, cx| {
                    forum.menu = None;
                    cx.notify();
                });
            });
        Some(
            Popout::new("forum-sort-popout", at)
                .bare()
                .child(menu)
                .into_any_element(),
        )
    }
}
