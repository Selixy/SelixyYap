use gpui::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{Glyph, Icon, ListItem, color, metrics, theme};

const MARK: f32 = 20.0;
const DOT: f32 = 10.0;
const MARK_BORDER: f32 = 2.0;

#[derive(IntoElement)]
pub(crate) struct Check {
    pub(super) row: ListItem,
    pub(super) on: bool,
    pub(super) round: bool,
}

impl Check {
    pub(crate) fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Self {
        Self {
            row: ListItem::new(id).label(label.into()),
            on,
            round: false,
        }
    }

    pub(crate) fn round(mut self, round: bool) -> Self {
        self.round = round;
        self
    }

    pub(crate) fn detail(mut self, detail: &str) -> Self {
        if !detail.is_empty() {
            self.row = self.row.sublabel(SharedString::from(detail.to_owned()));
        }
        self
    }

    pub(crate) fn on_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.row = self.row.on_click(listener);
        self
    }
}

impl RenderOnce for Check {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = theme(cx);
        let edge = if self.on { colors.accent } else { colors.muted };
        let inner: Option<AnyElement> = match (self.on, self.round) {
            (true, true) => Some(
                div()
                    .size(px(DOT))
                    .rounded_full()
                    .bg(color(colors.accent))
                    .into_any_element(),
            ),
            (true, false) => Some(
                Glyph::new(Icon::Check)
                    .size(metrics::ICON_SMALL)
                    .color(color(colors.on_accent))
                    .into_any_element(),
            ),
            (false, _) => None,
        };
        let radius = if self.round {
            MARK / 2.0
        } else {
            metrics::RADIUS_XS
        };
        let mark = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(MARK))
            .rounded(px(radius))
            .border(px(MARK_BORDER))
            .border_color(color(edge))
            .when(self.on && !self.round, |mark| mark.bg(color(colors.accent)))
            .children(inner);
        self.row.leading(mark)
    }
}
