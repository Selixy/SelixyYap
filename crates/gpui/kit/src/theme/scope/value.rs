use gpui::{AnyElement, IntoElement};
use selixyyap_theme::theme::Theme;

pub struct Themed {
    pub(super) theme: Theme,
    pub(super) child: AnyElement,
}

pub fn themed(theme: Theme, child: impl IntoElement) -> Themed {
    Themed {
        theme,
        child: child.into_any_element(),
    }
}

impl IntoElement for Themed {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}
