use gpui::{
    Context, Div, InteractiveElement, IntoElement, MouseButton, ParentElement, Render, Styled,
    Window, div, prelude::FluentBuilder, px,
};

use selixyyap_theme::backdrop::NORMAL_BORDER_WASH;

use super::{bar::bar, lead::lead};
use crate::{
    TEXT_INPUT_CONTEXT, TextInput, border_wash_color, color,
    elements::control::text_input::view::{
        element::TextElement,
        menu::{popup, press_right},
    },
    metrics, plain_theme, theme,
};

impl TextInput {
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn area(mut self, height: f32) -> Self {
        self.area = Some(height);
        self
    }
}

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
        let theme = if self.sunken {
            plain_theme(cx)
        } else {
            theme(cx)
        };
        let search = self.leading.is_some();
        let edge = match (self.focus.is_focused(window), search && !self.sunken) {
            (true, _) => color(theme.accent),
            (false, true) => border_wash_color(NORMAL_BORDER_WASH, cx),
            (false, false) => color(theme.outline_field),
        };
        let (height, size, line) = if self.small {
            (
                metrics::FIELD_SMALL_HEIGHT,
                metrics::SMALL_TEXT_SIZE,
                metrics::SMALL_LINE_HEIGHT,
            )
        } else {
            (
                metrics::FIELD_MIN_HEIGHT,
                metrics::TEXT_SIZE,
                metrics::LINE_HEIGHT,
            )
        };
        let inset = if search {
            0.0
        } else {
            (height - line) / 2.0 - metrics::BORDER
        };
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
                    .min_h(px(height))
                    .px(px(metrics::SPACE_SM))
                    .when(self.leading.is_some(), |field| {
                        field
                            .pl(px(metrics::SPACE_XXS))
                            .gap(px(metrics::SPACE_XXS))
                    })
                    .py(px(inset))
                    .rounded(px(metrics::RADIUS_SM))
                    .border_1()
                    .border_color(edge)
                    .bg(color(if search || self.sunken {
                        theme.sunken
                    } else {
                        theme.field
                    }))
                    .text_color(color(theme.text))
                    .text_size(px(size))
                    .line_height(px(line))
            })
            .when_some(self.area, |field, height| {
                field
                    .items_start()
                    .min_h(px(height))
                    .pt(px(metrics::FIELD_AREA_TOP))
            });
        let menu = popup(self, cx);
        let format = bar(self, window, cx);
        let leading = lead(self, cx);
        wired(field, cx)
            .children(leading)
            .child(TextElement::new(cx.entity()))
            .children(menu)
            .children(format)
    }
}
