use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, Styled, Window, canvas, div,
};

use super::{
    Scrollbar,
    bar::{Grip, Ink, ScrollSource, paint_bar},
};
use selixyyap_theme::backdrop::{MUTED_WASH, Rgba, WASH};

use crate::{backdrop_gradient, color, theme};

#[derive(IntoElement)]
pub struct ScrollbarOverlay {
    id: ElementId,
    source: ScrollSource,
    kind: Scrollbar,
    content: Option<AnyElement>,
}

impl ScrollbarOverlay {
    pub fn new(id: impl Into<ElementId>, source: impl Into<ScrollSource>) -> Self {
        Self {
            id: id.into(),
            source: source.into(),
            kind: Scrollbar::default(),
            content: None,
        }
    }

    pub fn kind(mut self, kind: Scrollbar) -> Self {
        self.kind = kind;
        self
    }

    pub fn on(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

impl RenderOnce for ScrollbarOverlay {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let grip = window
            .use_keyed_state(self.id, cx, |_, _| Grip::default())
            .read(cx)
            .clone();
        let colours = theme(cx);
        let ink = Ink {
            thumb: color(match self.kind {
                Scrollbar::Auto | Scrollbar::AutoThemed | Scrollbar::AutoFade => {
                    colours.scrollbar_auto
                }
                _ => colours.scrollbar_thin,
            }),
            track: (self.kind == Scrollbar::AutoThemed && backdrop_gradient(cx).is_some()).then(
                || {
                    color(
                        Rgba {
                            a: MUTED_WASH,
                            ..WASH
                        }
                        .into(),
                    )
                },
            ),
        };
        let (kind, source) = (self.kind, self.source);
        let bar = canvas(
            |_, _, _| (),
            move |area, (), window, _| paint_bar(kind, source, grip, area, ink, window),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let Some(content) = self.content else {
            return bar.into_any_element();
        };
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(content)
            .child(bar)
            .into_any_element()
    }
}
