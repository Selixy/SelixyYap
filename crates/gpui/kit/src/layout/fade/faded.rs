use gpui::{AnyElement, Bounds, ContentFade, ContentMask, IntoElement, Pixels, px};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BottomFade {
    pub height: f32,
    pub clear: f32,
}

pub struct Faded {
    pub(super) child: AnyElement,
    pub(super) fade: Option<BottomFade>,
}

pub fn faded(child: impl IntoElement, fade: Option<BottomFade>) -> Faded {
    Faded {
        child: child.into_any_element(),
        fade,
    }
}

pub(super) fn mask(bounds: Bounds<Pixels>, fade: BottomFade) -> ContentMask<Pixels> {
    let bottom = bounds.bottom();
    ContentMask {
        bounds,
        fade: ContentFade {
            start: bottom - px(fade.height),
            end: bottom - px(fade.clear),
        },
    }
}

impl IntoElement for Faded {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}
