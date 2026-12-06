use gpui::{AnyElement, IntoElement, ParentElement, Styled, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::Switch;

use super::with_preview;
use crate::common::{Ui, line, link, note, setting_row};
use crate::pages::inputs::accessibility::widgets::{
    Mark, field_row, nothing, options, scale, switch_row,
};

pub(crate) fn text_section(ui: Ui<'_>) -> AnyElement {
    let sizes = [12, 14, 15, 16, 18, 20, 24]
        .into_iter()
        .map(|size| {
            let mark = Mark::at(format!("{size}px"), (size as f32 - 12.0) / 12.0).tick();
            if size == 16 { mark.current() } else { mark }
        })
        .collect();
    let rows = vec![
        field_row(
            ui,
            tr("settings.messages.text_size_in_chat"),
            tr("settings.messages.adjust_the_size_of_the_chat_font"),
            scale(ui, sizes, 4.0 / 12.0),
        ),
        switch_row(
            ui,
            "accessibility-underline-links",
            tr("settings.messages.always_underline_links"),
            Some(tr("settings.messages.make_links_stand_out_more").into()),
            false,
        ),
        pseudonyms(ui),
    ];
    with_preview(ui, "settings.messages.text_readability", rows)
}

pub(crate) fn density_section(ui: Ui<'_>) -> AnyElement {
    let rows = vec![
        field_row(
            ui,
            tr("settings.messages.interface_density"),
            tr("settings.messages.adjust_the_spacing_between_server_channe"),
            options(
                ui,
                vec![
                    (tr("settings.messages.compact").into(), false),
                    (tr("common.default").into(), true),
                    (tr("settings.messages.spacious").into(), false),
                ],
            ),
        ),
        field_row(
            ui,
            tr("settings.messages.chat_message_display"),
            tr("settings.messages.changes_how_chat_messages_look"),
            options(
                ui,
                vec![
                    (tr("common.default").into(), true),
                    (tr("settings.messages.compact").into(), false),
                ],
            ),
        ),
        field_row(
            ui,
            tr("settings.messages.space_between_message_groups"),
            tr("settings.messages.adjust_the_spacing_between_message_group"),
            scale(ui, group_spacing(), 16.0 / 24.0),
        ),
    ];
    with_preview(ui, "settings.messages.visual_density", rows)
}

fn group_spacing() -> Vec<Mark> {
    [0, 4, 8, 16, 24]
        .into_iter()
        .map(|size| {
            let mark = Mark::at(format!("{size}px"), size as f32 / 24.0).tick();
            if size == 16 { mark.current() } else { mark }
        })
        .collect()
}

fn pseudonyms(ui: Ui<'_>) -> AnyElement {
    let words = line()
        .gap(px(0.))
        .child(note(ui, tr("settings.messages.enables_the")))
        .child(link(ui, "accessibility-name-styles", tr("settings.messages.name_styles"), nothing))
        .child(note(ui, tr("settings.messages.that_include_a_font_an_effect_and_a_colo")));
    setting_row(
        ui,
        tr("settings.appearance.show_name_styles"),
        vec![words.into_any_element()],
        Some(Switch::new("accessibility-name-styles", true).into_any_element()),
    )
}
