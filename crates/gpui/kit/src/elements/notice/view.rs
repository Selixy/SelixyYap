use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use selixyyap_theme::backdrop::{BORDER_WASH, HOVER_WASH};

use super::metrics::{
    BUTTON_GAP, BUTTON_HEIGHT, BUTTON_PADDING, BUTTON_RADIUS, CLOSE_ICON, CLOSE_SIZE,
    END_PADDING, HEIGHT, START_PADDING,
};
use crate::{
    Glyph, Icon, Listener, NoticeTone, metrics, notice_button_color, notice_colors, wash_color,
};

#[derive(IntoElement)]
pub struct Notice {
    id: ElementId,
    message: SharedString,
    tone: NoticeTone,
    action: Option<(SharedString, Listener<ClickEvent>)>,
    close: Option<Listener<ClickEvent>>,
}

impl Notice {
    pub fn new(id: impl Into<ElementId>, tone: NoticeTone, message: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            message: message.into(),
            tone,
            action: None,
            close: None,
        }
    }

    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(click)));
        self
    }

    pub fn on_close(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.close = Some(Rc::new(click));
        self
    }
}

fn button(label: SharedString, click: Listener<ClickEvent>, ink: Hsla) -> impl IntoElement {
    div()
        .id("notice-action")
        .flex()
        .flex_none()
        .items_center()
        .h(px(BUTTON_HEIGHT))
        .ml(px(BUTTON_GAP))
        .px(px(BUTTON_PADDING))
        .border(px(metrics::BORDER))
        .border_color(ink)
        .rounded(px(BUTTON_RADIUS))
        .cursor_pointer()
        .hover(|style| style.bg(wash_color(HOVER_WASH)))
        .child(label)
        .on_click(move |event, window, cx| click(event, window, cx))
}

fn close(click: Listener<ClickEvent>, ink: Hsla) -> impl IntoElement {
    div()
        .id("notice-close")
        .absolute()
        .top_0()
        .right_0()
        .flex()
        .items_center()
        .justify_center()
        .size(px(CLOSE_SIZE))
        .cursor_pointer()
        .child(Glyph::new(Icon::X).size(CLOSE_ICON).color(ink))
        .on_click(move |event, window, cx| click(event, window, cx))
}

impl RenderOnce for Notice {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (ground, ink) = notice_colors(self.tone, cx);
        let button_ink = notice_button_color(self.tone, cx);
        div()
            .id(self.id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w_full()
            .h(px(HEIGHT + metrics::BORDER))
            .pl(px(START_PADDING))
            .pr(px(END_PADDING))
            .border_t(px(metrics::BORDER))
            .border_l(px(metrics::BORDER))
            .border_color(wash_color(BORDER_WASH))
            .rounded_tl(px(metrics::RADIUS_SM))
            .bg(ground)
            .text_color(ink)
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .child(div().truncate().child(self.message))
            .when_some(self.action, |notice, (label, click)| {
                notice.child(button(label, click, button_ink))
            })
            .when_some(self.close, |notice, click| notice.child(close(click, ink)))
    }
}
