use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Styled, Window, div, px,
};
use selixyyap_chat::{
    Surface,
    people::{Avatar, Name},
};
use selixyyap_core::{chat::ChatMessage, clock, i18n::tr};
use selixyyap_gpui_kit::{
    Icon, IconButton, border_subtle, color, metrics, scoped_theme, theme, viewer_theme,
};
use selixyyap_gpui_session::Session;

use crate::overlay::viewer::{
    media::Frame,
    state::{Kind, Shown, Viewer},
};

pub(super) fn control(cx: &gpui::App) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(metrics::RADIUS_MD))
        .border_1()
        .border_color(color(border_subtle(cx)))
        .bg(color(theme(cx).surface_highest))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

impl Viewer {
    pub(in crate::overlay::viewer::view) fn chrome(
        &mut self,
        shown: &Shown,
        message: &ChatMessage,
        frame: &Frame,
        window: &mut Window,
        cx: &Context<'_, Self>,
    ) -> Vec<AnyElement> {
        if !matches!(shown.kind, Kind::Picture | Kind::Video) {
            return vec![self.plain_bar(shown, message, cx).into_any_element()];
        }
        let _viewer = scoped_theme(viewer_theme(cx));
        let close = IconButton::new("viewer-close", Icon::X)
            .plain()
            .glyph_size(metrics::VIEWER_CONTROL_GLYPH)
            .tooltip(tr("common.close"))
            .w_full()
            .h_full()
            .on_click(cx.listener(|viewer, _, window, cx| viewer.close(window, cx)));
        let close = control(cx)
            .absolute()
            .top(px(metrics::VIEWER_MARGIN_Y))
            .right(px(metrics::VIEWER_MARGIN_X))
            .size(px(metrics::VIEWER_CONTROL))
            .opacity(frame.pinned)
            .child(close);
        let mut parts = vec![close.into_any_element()];
        if frame.chrome > 0.0 {
            parts.push(
                self.author(message, cx)
                    .opacity(frame.chrome)
                    .into_any_element(),
            );
            let actions = self.actions(shown, message, cx).opacity(frame.chrome);
            parts.push(actions.into_any_element());
            parts.extend(self.gallery(shown, message, frame, window, cx));
        }
        parts.extend(self.more_menu(shown, message, cx));
        parts
    }

    fn author(&self, message: &ChatMessage, cx: &Context<'_, Self>) -> Div {
        let chat = Session::chat(&self.session, Surface::Timeline, cx);
        let sent = chat.clock.sent(message, clock::now_ms() / 1000);
        let avatar = Avatar::new("viewer-avatar", message.author.clone(), chat.clone())
            .size(metrics::VIEWER_CONTROL)
            .picture(message.avatar.as_deref());
        let name = Name::new("viewer-author", message.author.clone(), chat)
            .color(message.color)
            .style(message.style.as_deref().copied())
            .size(metrics::TEXT_SIZE);
        let words = div()
            .flex()
            .flex_col()
            .font_weight(FontWeight::SEMIBOLD)
            .max_w(px(metrics::VIEWER_AUTHOR_WIDTH))
            .min_w_0()
            .child(name)
            .child(
                div()
                    .text_size(px(metrics::TIME_TEXT_SIZE))
                    .line_height(px(metrics::SPACE_MD))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(color(theme(cx).muted))
                    .child(sent),
            );
        div()
            .absolute()
            .top(px(metrics::VIEWER_MARGIN_Y))
            .left(px(metrics::VIEWER_MARGIN_X))
            .h(px(metrics::VIEWER_CONTROL))
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_SM))
            .child(avatar)
            .child(words)
    }
}
