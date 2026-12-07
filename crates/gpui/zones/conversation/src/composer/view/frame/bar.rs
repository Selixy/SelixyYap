use gpui::{
    App, Context, Corners, Div, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use selixyyap_gpui_kit::{Level, color, framed_ground, metrics, theme};
use selixyyap_gpui_words::WordBubble;

use crate::composer::view::{
    banner::banner,
    buttons::buttons,
    notice::{closed, request, typing},
};
use crate::composer::{Composer, Mode, files::attach};

pub(in crate::composer::view) const BOX_PADDING: f32 = 17.0;
const FIELD_LEFT: f32 = 20.0;

pub(in crate::composer::view) fn boxed(cx: &App) -> Div {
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
    fn anchored(&self, body: impl IntoElement, cx: &App) -> Div {
        div()
            .relative()
            .w_full()
            .children(typing(&self.facts.typing, &self.facts.typing_marks, cx))
            .child(body)
    }

    fn writing(&self, cx: &mut Context<'_, Self>) -> impl IntoElement + use<> {
        let head = self
            .facts
            .banner
            .as_ref()
            .map(|shown| banner(&self.session, shown, cx));
        let field = Self::keyed(WordBubble::keyed(&self.words, div(), cx), cx)
            .flex_1()
            .min_w_0()
            .pl(px(FIELD_LEFT))
            .pr(px(metrics::SPACE_MD))
            .py(px(BOX_PADDING))
            .text_color(color(theme(cx).text))
            .text_size(px(metrics::TEXT_SIZE))
            .line_height(px(metrics::LINE_HEIGHT))
            .child(self.input.clone());
        let add = attach(self, cx);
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
            .child(self.anchored(writing, cx))
    }
}

impl Render for Composer {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let area = div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .px(px(metrics::SPACE_XS))
            .pb(px(metrics::SPACE_XS));
        match &self.facts.mode {
            Mode::Hidden => div(),
            _ if self.inline => div().w_full().child(self.editor(cx)),
            Mode::Writing => area.child(self.writing(cx)),
            Mode::Closed(words) => area.child(self.anchored(closed(words.clone(), cx), cx)),
            Mode::Request(title) => {
                let asked = request(&self.session, title.clone(), cx);
                area.child(self.anchored(asked, cx))
            }
        }
    }
}
