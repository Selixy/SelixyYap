use gpui::{
    App, Context, Corners, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use selixyyap_gpui_kit::{Level, color, framed_ground, metrics, theme};

use super::{
    banner::banner,
    buttons::buttons,
    notice::{closed, request, typing},
};
use crate::composer::{Composer, Mode, files::attach};

pub(super) const BOX_PADDING: f32 = 17.0;
const FIELD_LEFT: f32 = 20.0;

pub(super) fn boxed(cx: &App) -> gpui::Div {
    let theme = theme(cx);
    let outer = Corners::all(px(metrics::RADIUS_SM));
    framed_ground(cx, Level::Highest, theme.field, outer, [metrics::BORDER; 4])
        .flex()
        .flex_col()
        .w_full()
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(theme.outline_field))
}

impl Composer {
    fn writing(&self, cx: &mut Context<'_, Self>) -> impl IntoElement + use<> {
        let head = self
            .facts
            .banner
            .as_ref()
            .map(|shown| banner(&self.session, shown, cx));
        let field = Self::keyed(div(), cx)
            .flex_1()
            .min_w_0()
            .pl(px(FIELD_LEFT))
            .pr(px(metrics::SPACE_MD))
            .py(px(BOX_PADDING))
            .text_color(color(theme(cx).text))
            .text_size(px(metrics::TEXT_SIZE))
            .line_height(px(metrics::LINE_HEIGHT))
            .child(self.input.clone());
        let add = attach(&self.session, self.facts.attach);
        let pickers = buttons(self, cx);
        let line = div()
            .flex()
            .items_start()
            .w_full()
            .child(add)
            .child(field)
            .child(pickers);
        let pills = self.suggest.update(cx, |suggest, cx| suggest.pills(cx));
        let writing = boxed(cx)
            .children(head)
            .child(self.files.clone())
            .children(pills)
            .child(line);
        div()
            .flex()
            .flex_col()
            .w_full()
            .child(self.suggest.clone())
            .child(writing)
    }
}

impl Render for Composer {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let area = div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .px(px(metrics::SPACE_XS));
        let area = match &self.facts.mode {
            Mode::Hidden => return div(),
            Mode::Writing => area.child(self.writing(cx)),
            Mode::Closed(words) => area.child(closed(words.clone(), cx)),
            Mode::Request(title) => area.child(request(&self.session, title.clone(), cx)),
        };
        area.child(typing(&self.facts.typing, &self.facts.typing_marks, cx))
    }
}
