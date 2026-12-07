use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::{
    application::RoleInput,
    chat::RoleDetail,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::{CARD_ICON, Ui, heading, line, note};
use crate::pages::server::people::roles::send_role;

pub(super) fn everyone_card(ui: Ui<'_>, everyone: Option<&RoleDetail>) -> AnyElement {
    let name = everyone.map_or("@everyone", |role| role.name.as_str());
    let hover = ui.ink(|theme| theme.row_hover);
    let icon = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(CARD_ICON))
        .rounded(px(CARD_ICON))
        .bg(ui.ink(|theme| theme.field))
        .child(
            Glyph::new(Icon::Users)
                .size(metrics::ICON_MEDIUM)
                .color(ui.ink(|theme| theme.secondary)),
        );
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_XXS))
        .child(
            heading(ui, tr("common.default_permissions"))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(ui.ink(|theme| theme.secondary)),
        )
        .child(
            note(
                ui,
                fill(
                    tr("server_settings.list.applies_to_all_server_members"),
                    &[&name],
                ),
            )
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TINY_LINE_HEIGHT)),
        );
    let card = line()
        .id("roles-everyone")
        .py(px(metrics::SPACE_MD))
        .pl(px(metrics::SPACE_MD))
        .pr(px(metrics::SPACE_LG))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(ui.ink(|theme| theme.line))
        .bg(ui.ink(|theme| theme.raised))
        .child(icon)
        .child(words)
        .child(
            Glyph::new(Icon::ChevronRight)
                .size(metrics::ICON)
                .color(ui.ink(|theme| theme.secondary)),
        );
    match everyone {
        Some(role) => card
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .on_click(send_role(ui, RoleInput::Open(Some(role.id.clone()))))
            .into_any_element(),
        None => card.into_any_element(),
    }
}
