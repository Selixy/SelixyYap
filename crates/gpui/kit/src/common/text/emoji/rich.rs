use std::rc::Rc;

use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use selixyyap_gpui_constants::{Piece, pieces};

use super::twemoji::Twemoji;
use crate::metrics;

pub type CustomPicture = Rc<dyn Fn(&str, f32) -> AnyElement>;

#[derive(IntoElement)]
pub struct RichText {
    text: SharedString,
    side: Option<f32>,
    custom: Option<CustomPicture>,
    flush: bool,
}

impl RichText {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            side: None,
            custom: None,
            flush: false,
        }
    }

    pub fn custom(mut self, custom: CustomPicture) -> Self {
        self.custom = Some(custom);
        self
    }

    pub fn flush(mut self) -> Self {
        self.flush = true;
        self
    }

    pub fn side(mut self, side: f32) -> Self {
        self.side = Some(side);
        self
    }
}

fn emoji(picture: impl IntoElement, flush: bool) -> AnyElement {
    div()
        .flex_none()
        .mx(px(if flush { 0.0 } else { metrics::EMOJI_TEXT_GAP }))
        .child(picture)
        .into_any_element()
}

fn custom(
    name: &str,
    id: &str,
    (side, flush): (f32, bool),
    source: Option<&CustomPicture>,
) -> AnyElement {
    match source {
        Some(source) => emoji(source(id, side), flush),
        None => words(&format!(":{name}:")),
    }
}

fn words(words: &str) -> AnyElement {
    div()
        .min_w_0()
        .truncate()
        .child(words.to_owned())
        .into_any_element()
}

impl RenderOnce for RichText {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let found = pieces(&self.text);
        if !found.iter().any(|piece| !matches!(piece, Piece::Words(_))) {
            return self.text.into_any_element();
        }
        let size = window.text_style().font_size.to_pixels(window.rem_size());
        let side = self
            .side
            .unwrap_or_else(|| f32::from(size) * metrics::EMOJI_TEXT_SCALE);
        let flush = self.flush;
        div()
            .flex()
            .when(flush, |line| line.items_end())
            .when(!flush, |line| line.items_center())
            .min_w_0()
            .max_w_full()
            .overflow_hidden()
            .whitespace_nowrap()
            .children(found.into_iter().map(|piece| match piece {
                Piece::Emoji(found) => emoji(Twemoji::new(found.to_owned(), side), flush),
                Piece::Custom { name, id } => custom(name, id, (side, flush), self.custom.as_ref()),
                Piece::Words(found) => words(found),
            }))
            .into_any_element()
    }
}
