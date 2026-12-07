use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use crate::common::{Ui, page_section};
use crate::pages::inputs::accessibility::widgets::{
    Mark, field_row, scale, select_row, switch_row,
};

pub(crate) fn colour_section(ui: Ui<'_>, related: AnyElement) -> AnyElement {
    let percents = (0..=10)
        .map(|step| {
            let mark = Mark::at(format!("{}%", step * 10), step as f32 / 10.0);
            if step == 10 { mark.current() } else { mark }
        })
        .collect();
    let mut rows = vec![
        field_row(
            ui,
            tr("settings.messages.saturation"),
            tr("settings.messages.reduces_color_saturation_in_the_app_for_"),
            scale(ui, percents, 1.0),
        ),
        switch_row(
            ui,
            "accessibility-saturation-custom",
            tr("settings.messages.apply_saturation_setting_to_custom_color"),
            Some(tr("settings.messages.applies_the_setting_above_to_custom_colo").into()),
            false,
        ),
        switch_row(
            ui,
            "accessibility-high-contrast",
            tr("settings.messages.enable_high_contrast_mode"),
            Some(tr("settings.messages.improves_visibility_with_vivid_colors_an").into()),
            false,
        ),
        switch_row(
            ui,
            "accessibility-shop-cursor",
            tr("settings.messages.enable_custom_cursor_in_the_shop"),
            Some(tr("settings.messages.uses_a_custom_cursor_design_when_browsin").into()),
            true,
        ),
        select_row(
            ui,
            tr("settings.messages.role_colors"),
            tr("settings.messages.choose_how_you_want_role_colors_to_be_di").into(),
            tr("settings.messages.in_names").into(),
            334.0,
        ),
        select_row(
            ui,
            tr("settings.messages.official_messages"),
            tr("settings.messages.choose_how_official_developer_messages_a").into(),
            tr("common.default").into(),
            262.0,
        ),
        switch_row(
            ui,
            "accessibility-on-off-icons",
            tr("settings.messages.show_on_off_indicators"),
            Some(tr("settings.messages.on_forms_menus_and_settings_on_off_toggl").into()),
            false,
        ),
    ];
    rows.push(related);
    page_section(ui, tr("settings.messages.color_and_contrast"), rows)
}
