use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::application::{DEFAULT_ROLE_COLOR, ROLE_COLORS, RoleInput};
use selixyyap_gpui_kit::metrics;

use super::{
    custom::custom_swatch,
    swatches::{ROW, picks, pressable, swatch},
};
use crate::common::{Ui, line};
use crate::pages::server::people::roles::{Edit, send_role};

pub(crate) fn role_colours(
    ui: Ui<'_>,
    edit: &Edit<'_>,
) -> AnyElement {
    let (colour, editable) = (edit.draft.color, edit.editable);
    let is_default = colour == 0 || colour == DEFAULT_ROLE_COLOR;
    let custom = !is_default && !ROLE_COLORS.contains(&colour);
    let default = swatch(
        "role-colour-default",
        DEFAULT_ROLE_COLOR,
        (
            metrics::ROLE_SWATCH_WIDE,
            metrics::ROLE_SWATCH_TALL,
            metrics::ICON_MEDIUM,
        ),
        is_default,
    );
    let default_press = editable.then(|| send_role(ui, RoleInput::Color(DEFAULT_ROLE_COLOR)));
    let grid = div()
        .flex()
        .flex_col()
        .gap(px(metrics::ROLE_SWATCH_GAP))
        .child(picks(ui, (0, &ROLE_COLORS[..ROW]), colour, editable))
        .child(picks(ui, (1, &ROLE_COLORS[ROW..]), colour, editable));
    line()
        .items_start()
        .gap(px(metrics::ROLE_SWATCH_GAP))
        .child(pressable(default, default_press))
        .child(custom_swatch(ui, edit, custom))
        .child(grid)
        .into_any_element()
}
