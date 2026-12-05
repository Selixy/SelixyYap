use gpui::{
    AnyElement, App, ClickEvent, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use selixyyap_core::{
    gradient::{self, Campaign, VICE_CITY},
    i18n::tr,
    links::NITRO,
    selixyyap_discord::client_theme::{ClientTheme, Standard},
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, gradient_layers, metrics};

use super::{
    choose::{keep_client, show_client},
    tiles::{grid, sub_heading, theme_swatch},
};
use crate::common::{Ui, note, setting_label, stack};

fn gradient_face(client: &ClientTheme) -> gpui::Div {
    let face = div().relative().overflow_hidden();
    match gradient::of(client) {
        Some(found) => face.children(gradient_layers(&found)),
        None => face,
    }
}

fn base(dark: bool) -> Standard {
    if dark {
        Standard::Dark
    } else {
        Standard::Light
    }
}

pub(crate) fn preview_button(ui: Ui<'_>) -> AnyElement {
    let session = ui.handle.session();
    let shown = session.read(ui.cx).app().client_theme();
    let tried = shown.unwrap_or(ClientTheme::Preset(0));
    Button::new("preview-theme", tr("settings.view.preview_theme"))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Md)
        .on_click(show_client(session, tried))
        .into_any_element()
}

pub(crate) fn nitro_card(ui: Ui<'_>) -> Option<AnyElement> {
    let locked = ui.handle.session().read(ui.cx).app().client_themes_locked();
    locked.then(|| {
        let words = stack()
            .flex_1()
            .gap(px(metrics::SPACE_XXS))
            .child(setting_label(
                ui,
                tr("settings.appearance.style_your_discord"),
            ))
            .child(note(ui, tr("settings.appearance.style_your_discord_about")));
        div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_MD))
            .w_full()
            .p(px(metrics::SPACE_MD))
            .rounded(px(metrics::RADIUS_MD))
            .bg(ui.ink(|theme| theme.chat))
            .child(words)
            .child(
                Button::new("try-nitro-themes", tr("settings.appearance.give_it_a_try"))
                    .size(ButtonSize::Md)
                    .on_click(|_: &ClickEvent, _: &mut Window, cx: &mut App| cx.open_url(NITRO)),
            )
            .into_any_element()
    })
}

pub(crate) fn color_themes(ui: Ui<'_>) -> AnyElement {
    let session = ui.handle.session();
    let app = session.read(ui.cx).app();
    let shown = app.client_theme();
    let vice_city = gradient::preset(VICE_CITY)
        .filter(|_| {
            app.vice_city() != Campaign::Hidden || shown == Some(ClientTheme::Preset(VICE_CITY))
        })
        .into_iter();
    let tiles = gradient::listed()
        .chain(vice_city)
        .map(|preset| {
            let client = ClientTheme::Preset(preset.id);
            let locked = app.gradient_locked(preset.id);
            let press: Box<dyn Fn(&ClickEvent, &mut Window, &mut App)> = if locked {
                Box::new(show_client(session, client.clone()))
            } else {
                Box::new(keep_client(
                    session,
                    base(preset.dark),
                    Some(client.clone()),
                ))
            };
            theme_swatch(
                ui,
                SharedString::from(format!("gradient-{}", preset.id)),
                gradient_face(&client),
                (shown.as_ref() == Some(&client), locked),
                press,
            )
        })
        .collect();
    stack()
        .gap(px(metrics::SPACE_XS))
        .child(sub_heading(ui, tr("settings.appearance.app_themes")))
        .child(note(
            ui,
            tr("settings.view.make_discord_yours_only_with_nitro"),
        ))
        .child(div().pt(px(metrics::SPACE_XS)).child(grid(tiles)))
        .into_any_element()
}
