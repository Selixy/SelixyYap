use gpui::{
    AnyElement, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::people::Avatar;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::{ACCOUNT_LINE_GAP, ACCOUNT_PEN_SIZE, Press, Ui};

const FACE: f32 = 48.0;

pub(crate) fn account_header(ui: Ui<'_>, selected: bool, press: Press) -> AnyElement {
    let state = ui.handle.session().read(ui.cx).state();
    let name = state
        .account_name
        .clone()
        .or_else(|| state.account_username.clone())
        .unwrap_or_default();
    let avatar = Avatar::new(
        "settings-face",
        SharedString::from(name.clone()),
        ui.chat.clone(),
    )
    .size(FACE)
    .picture(state.account_avatar.as_deref())
    .decoration(
        state
            .cosmetics
            .decoration(state.account_decoration.as_deref()),
    )
    .moving(state.cosmetics.moving)
    .ground(ui.ink(|theme| theme.chat));
    let muted = ui.ink(|theme| theme.secondary);
    let (active, hover) = (
        ui.ink(|theme| theme.active),
        ui.ink(|theme| theme.row_hover),
    );
    div()
        .id("settings-edit-profiles")
        .flex()
        .flex_none()
        .items_center()
        .w_full()
        .p(px(metrics::SPACE_XS))
        .gap(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .cursor_pointer()
        .when(selected, |row| row.bg(active))
        .when(!selected, |row| row.hover(move |style| style.bg(hover)))
        .on_click(move |event, window, cx| press(event, window, cx))
        .child(avatar)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(ACCOUNT_LINE_GAP))
                .child(
                    div()
                        .truncate()
                        .text_size(px(metrics::TEXT_SIZE))
                        .line_height(px(metrics::NAV_LINE_HEIGHT))
                        .font_weight(FontWeight::MEDIUM)
                        .child(name),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(metrics::SPACE_XXS))
                        .text_size(px(metrics::SMALL_TEXT_SIZE))
                        .line_height(px(metrics::SMALL_LINE_HEIGHT))
                        .text_color(muted)
                        .child(div().truncate().child(tr("settings.edit_profiles")))
                        .child(Glyph::new(Icon::SettingsPencil).size(ACCOUNT_PEN_SIZE).color(muted)),
                ),
        )
        .into_any_element()
}
