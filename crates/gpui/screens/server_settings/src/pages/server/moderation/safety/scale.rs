use gpui::{AnyElement, App, ClickEvent, Window};
use selixyyap_core::{
    application::{Action, SafetyChoice, SettingsChoice},
    i18n::tr,
};
use selixyyap_server_settings::{Level, NOT_FOR_COMMUNITY};

use crate::{
    common::{Row, Shown, Ui, bar_row, card, options},
    root::ServerSettings,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SafetyScale {
    Verification,
    Filters,
}

impl SafetyScale {
    fn id(self) -> &'static str {
        match self {
            Self::Verification => "safety-verification",
            Self::Filters => "safety-filters",
        }
    }
}

pub(super) fn scale(
    ui: Ui<'_>,
    which: SafetyScale,
    list: &'static [Level],
    chosen: u8,
    offered: impl Fn(u8) -> bool,
    ready: bool,
    pick: fn(u8) -> SafetyChoice,
) -> AnyElement {
    let open = ui.screen.local.scale == Some(which);
    let shown = list
        .iter()
        .find(|level| level.0 == chosen)
        .map_or_else(
            || Shown {
                title: "".into(),
                about: "".into(),
            },
            |level| Shown {
                title: tr(level.1).into(),
                about: tr(level.2).into(),
            },
        );
    let body = open.then(|| {
        let rows = list
            .iter()
            .enumerate()
            .map(|(index, &(value, title, about, colour))| {
                let offered = offered(value);
                let row = Row {
                    title: tr(title).into(),
                    about: Some(tr(if offered { about } else { NOT_FOR_COMMUNITY }).into()),
                    colour: colour.map(|colour| gpui::rgb(colour).into()),
                    chosen: value == chosen,
                };
                let press = (ready && offered).then(|| {
                    ui.handle
                        .send(move || Action::ChooseServerSetting(SettingsChoice::Safety(pick(value))))
                });
                bar_row(ui, (which.id(), index), row, press)
            })
            .collect();
        options(rows)
    });
    card(
        ui,
        which.id(),
        shown,
        tr("common.edit").into(),
        toggle(ui, which, open),
        body,
    )
}

fn toggle(
    ui: Ui<'_>,
    which: SafetyScale,
    open: bool,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let screen = ui.handle.screen();
    move |_, _, cx| {
        screen
            .update(cx, |screen: &mut ServerSettings, cx| {
                screen.local.scale = (!open).then_some(which);
                cx.notify();
            })
            .ok();
    }
}
