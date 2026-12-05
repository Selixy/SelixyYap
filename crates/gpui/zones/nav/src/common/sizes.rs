use gpui::{App, Div, Styled, div, px};
use selixyyap_core::application::AppState;
use selixyyap_gpui_call::dock_height;
use selixyyap_gpui_kit::metrics;

use crate::resize::sidebar_width;

pub(crate) const ROW_GAP: f32 = 1.0;
pub(crate) const PANEL_SPACING: f32 = metrics::ACCOUNT_PANEL_SPACING;
pub(crate) const PANEL_HEIGHT: f32 = metrics::ACCOUNT_PANEL_HEIGHT;
pub(crate) const PANEL_RESERVE: f32 = PANEL_HEIGHT + 2.0 * PANEL_SPACING;
pub(crate) const LIST_BOTTOM_PADDING: f32 = PANEL_SPACING + metrics::SCROLL_FADE_HEIGHT;

pub(crate) fn list_width(cx: &App) -> f32 {
    sidebar_width(cx) - metrics::RAIL_WIDTH
}

pub(crate) fn panel_width(cx: &App) -> f32 {
    sidebar_width(cx) - 2.0 * PANEL_SPACING
}

pub(crate) fn panel_reserve(state: &AppState) -> f32 {
    PANEL_RESERVE + dock_height(state)
}

pub(crate) fn list_viewport(state: &AppState) -> Div {
    let inset = panel_reserve(state) - LIST_BOTTOM_PADDING;
    div().relative().flex().flex_col().flex_1().min_h_0().w_full().mb(px(inset))
}
