use gpui::{App, Hsla};
use selixyyap_gpui_kit::{color, metrics, theme};

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub size: f32,
    pub line_height: f32,
    pub ink: Hsla,
}

impl Look {
    pub fn message(cx: &App) -> Self {
        Self {
            size: metrics::TEXT_SIZE,
            line_height: metrics::LINE_HEIGHT,
            ink: color(theme(cx).text),
        }
    }
}
