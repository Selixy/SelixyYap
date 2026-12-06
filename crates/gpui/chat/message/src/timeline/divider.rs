use gpui::{
    App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, px,
};
use selixyyap_core::{clock, i18n::tr};
use selixyyap_gpui_kit::{Separator, color, metrics, theme};

use crate::common::{EDITED_TEXT_SIZE, line};

pub const DIVIDER_HEIGHT: f32 = 26.0;

#[derive(IntoElement)]
pub struct Divider {
    day: Option<SharedString>,
    unread: bool,
}

impl Divider {
    pub fn day(timestamp: u64) -> Self {
        Self {
            day: Some(clock::day(timestamp).into()),
            unread: false,
        }
    }

    pub fn unread() -> Self {
        Self {
            day: None,
            unread: true,
        }
    }

    pub fn with_unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }
}

fn rule(ink: Hsla) -> Separator {
    Separator::horizontal().flex_1().bg(ink)
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let (stroke, ink) = if self.unread {
            (color(theme.danger), color(theme.danger))
        } else {
            (color(theme.line), color(theme.muted))
        };
        let mut divider = line()
            .w_full()
            .h(px(DIVIDER_HEIGHT))
            .px(px(metrics::MESSAGE_MARGIN))
            .child(rule(stroke));
        if let Some(day) = self.day {
            let label = div()
                .px(px(metrics::SPACE_XS))
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink)
                .child(day);
            divider = divider.child(label).child(rule(stroke));
        }
        if self.unread {
            let pill = div()
                .px(px(metrics::SPACE_XXS))
                .rounded(px(metrics::RADIUS_XS))
                .bg(stroke)
                .text_size(px(EDITED_TEXT_SIZE))
                .font_weight(FontWeight::BOLD)
                .text_color(color(theme.on_danger))
                .child(tr("common.new"));
            divider = divider.child(pill);
        }
        divider
    }
}
