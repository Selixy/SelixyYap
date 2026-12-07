use gpui::{App, IntoElement, Refineable, RenderOnce, StyleRefinement, Styled, Window, div, px};

use crate::{border_subtle, color, metrics, theme};

#[derive(IntoElement)]
pub struct Separator {
    vertical: bool,
    subtle: bool,
    style: StyleRefinement,
}

impl Separator {
    pub fn horizontal() -> Self {
        Self {
            vertical: false,
            subtle: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn vertical() -> Self {
        Self {
            vertical: true,
            subtle: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn subtle(mut self) -> Self {
        self.subtle = true;
        self
    }
}

impl Styled for Separator {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Separator {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = if self.subtle {
            border_subtle(cx)
        } else {
            theme(cx).line
        };
        let line = div().flex_none().bg(color(ink));
        let mut line = if self.vertical {
            line.w(px(metrics::BORDER)).h_full()
        } else {
            line.h(px(metrics::BORDER)).w_full()
        };
        line.style().refine(&self.style);
        line
    }
}
