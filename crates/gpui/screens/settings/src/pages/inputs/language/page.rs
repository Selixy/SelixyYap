use gpui::{AnyElement, App, ClickEvent, IntoElement, ParentElement, Styled, Window, div, px};
use selixyyap_core::{
    application::Action,
    i18n::{Language, tr},
    selixyyap_discord::display_settings::Edit,
};
use selixyyap_gpui_kit::metrics;

use super::{
    flags::{flag, flag_room},
    spelling::spelling,
};
use crate::common::{
    Choice, Pick, RADIO_GROUP_GAP, RADIO_HEADING_PAD, Ui, note, radio, select_with, setting_label,
    stack,
};

fn pick_language(
    ui: Ui<'_>,
    place: usize,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    ui.handle.modify(move |layout, root, _| {
        let Some(language) = Language::offered().get(place).copied() else {
            return;
        };
        let prefs = &mut layout.prefs;
        prefs.interface_language = Some(language.code().to_owned());
        prefs.settle_clock();
        prefs.apply_language();
        selixyyap_layout::store(root, "interface_language", language.code());
    })
}

fn languages(ui: Ui<'_>) -> AnyElement {
    let session = ui.handle.session();
    let current = session.read(ui.cx).layout().prefs.language_place();
    let offered = Language::offered();
    let chosen = offered.get(current);
    let shown = chosen
        .map(|language| language.name().to_owned())
        .unwrap_or_default();
    let localized = chosen.map(|language| language.name().to_owned().into());
    let leading = chosen
        .and_then(|language| flag(language.code()))
        .map(flag_room);
    let picks = offered
        .iter()
        .enumerate()
        .map(|(place, language)| {
            Pick::new(language.name().to_owned(), pick_language(ui, place)).chosen(place == current)
        })
        .collect();
    let heading = stack()
        .gap(px(metrics::SPACE_XXS))
        .child(setting_label(
            ui,
            tr("settings.appearance.select_a_language"),
        ))
        .child(note(ui, tr("settings.language_time.choose_language")));
    stack()
        .gap(px(metrics::SPACE_XS))
        .child(heading)
        .child(select_with(
            ui,
            "language-select",
            leading,
            shown,
            localized,
            picks,
        ))
        .into_any_element()
}

fn pick_hour_cycle(ui: Ui<'_>, code: u8) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let kept = ui.handle.modify(move |layout, root, _| {
        let prefs = &mut layout.prefs;
        prefs.set_hour_cycle(code);
        prefs.apply_clock();
        selixyyap_layout::store(root, "hour_cycle", code);
        selixyyap_layout::store(root, "twelve_hour_clock", prefs.twelve_hour_clock);
    });
    let account = ui
        .handle
        .send(move || Action::Display(Edit::HourCycle(code)));
    move |event, window, cx| {
        kept(event, window, cx);
        account(event, window, cx);
    }
}

fn hour_cycle(ui: Ui<'_>) -> AnyElement {
    let current = ui
        .handle
        .session()
        .read(ui.cx)
        .layout()
        .prefs
        .hour_cycle_code();
    let titles = [
        tr("settings.messages.auto"),
        tr("settings.messages.12_hour"),
        tr("settings.messages.24_hour"),
    ];
    let options = titles.into_iter().enumerate().map(|(code, title)| {
        radio(
            ui,
            ("hour-cycle", code),
            Choice {
                title: title.into(),
                about: None,
                colour: None,
                chosen: usize::from(current) == code,
            },
            Some(pick_hour_cycle(ui, code as u8)),
        )
    });
    stack()
        .gap(px(metrics::SPACE_XS))
        .child(
            div()
                .pb(px(RADIO_HEADING_PAD))
                .child(setting_label(ui, tr("settings.messages.time_format"))),
        )
        .child(stack().gap(px(RADIO_GROUP_GAP)).children(options))
        .into_any_element()
}

pub(crate) fn language_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    vec![
        div()
            .flex()
            .flex_col()
            .w_full()
            .pt(px(metrics::BARE_PAGE_TOP))
            .gap(px(metrics::SPACE_LG))
            .child(languages(ui))
            .child(hour_cycle(ui))
            .child(spelling(ui))
            .into_any_element(),
    ]
}
