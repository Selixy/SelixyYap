use gpui::{
    Context, Div, InteractiveElement, IntoElement, MouseButton, ParentElement, Render, Styled,
    Window, div, prelude::FluentBuilder, px,
};

use super::bar::bar;
use crate::{
    TEXT_INPUT_CONTEXT, TextInput, color,
    elements::control::text_input::view::{
        element::TextElement,
        menu::{popup, press_right},
    },
    metrics, theme,
};

fn wired(field: Div, cx: &Context<'_, TextInput>) -> Div {
    field
        .on_action(cx.listener(TextInput::move_cursor))
        .on_action(cx.listener(TextInput::erase))
        .on_action(cx.listener(TextInput::select_everything))
        .on_action(cx.listener(TextInput::copy))
        .on_action(cx.listener(TextInput::cut))
        .on_action(cx.listener(TextInput::paste))
        .on_action(cx.listener(TextInput::submit))
        .on_action(cx.listener(TextInput::newline))
        .on_action(cx.listener(TextInput::cancel))
        .on_action(cx.listener(TextInput::format_selection))
        .on_mouse_down(MouseButton::Left, cx.listener(TextInput::press))
        .on_mouse_up(MouseButton::Left, cx.listener(TextInput::release))
        .on_mouse_up_out(MouseButton::Left, cx.listener(TextInput::release))
        .on_mouse_move(cx.listener(TextInput::drag))
        .on_mouse_down(MouseButton::Right, cx.listener(press_right))
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = theme(cx);
        let edge = if self.focus.is_focused(window) {
            theme.accent
        } else {
            theme.outline_field
        };
        let inset = (metrics::FIELD_MIN_HEIGHT - metrics::LINE_HEIGHT) / 2.0 - metrics::BORDER;
        let field = div()
            .key_context(TEXT_INPUT_CONTEXT)
            .track_focus(&self.focus)
            .flex()
            .items_center()
            .w_full()
            .min_w_0()
            .cursor_text()
            .when(self.boxed, |field| {
                field
                    .min_h(px(metrics::FIELD_MIN_HEIGHT))
                    .px(px(metrics::SPACE_SM))
                    .py(px(inset))
                    .rounded(px(metrics::RADIUS_SM))
                    .border_1()
                    .border_color(color(edge))
                    .bg(color(if self.sunken {
                        theme.sunken
                    } else {
                        theme.field
                    }))
                    .text_color(color(theme.text))
                    .text_size(px(metrics::TEXT_SIZE))
                    .line_height(px(metrics::LINE_HEIGHT))
            });
        let menu = popup(self, cx);
        let format = bar(self, window, cx);
        wired(field, cx)
            .child(TextElement::new(cx.entity()))
            .children(menu)
            .children(format)
    }
}
