use gpui::{AnyElement, ElementId, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::application::{Action, SettingsChoice};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::{Pick, Ui, select, select_with};

const SIGN: f32 = 14.0;

type Choose = fn(Option<String>) -> SettingsChoice;

type Shown<'a> = (&'static str, &'a [(String, String)], Option<&'a str>);

pub(super) fn channel_select(
    ui: Ui<'_>,
    id: impl Into<ElementId>,
    shown: Shown<'_>,
    choose: Choose,
) -> AnyElement {
    let (name, picks) = listed(ui, shown, choose);
    select(ui, id, name, picks)
}

pub(super) fn text_channel_select(
    ui: Ui<'_>,
    id: impl Into<ElementId>,
    (shown, server): (Shown<'_>, &str),
    choose: Choose,
) -> AnyElement {
    let sign = shown.2.map(|_| {
        div()
            .flex_none()
            .mr(px(-metrics::SPACE_XXS))
            .child(
                Glyph::new(Icon::Hash)
                    .size(SIGN)
                    .color(ui.ink(|theme| theme.muted)),
            )
            .into_any_element()
    });
    let category = shown
        .2
        .and_then(|channel| ui.app.settings_category(server, channel));
    let (name, picks) = listed(ui, shown, choose);
    select_with(ui, id, sign, name, category.map(SharedString::from), picks)
}

fn listed(
    ui: Ui<'_>,
    (none, channels, chosen): Shown<'_>,
    choose: Choose,
) -> (String, Vec<Pick>) {
    let mut picks = vec![pick(ui, none, None, chosen.is_none(), choose)];
    for (channel, name) in channels {
        let is = chosen == Some(channel.as_str());
        picks.push(pick(ui, name, Some(channel.clone()), is, choose));
    }
    let name = picks
        .iter()
        .find(|pick| pick.chosen)
        .map_or(none, |pick| pick.label.as_ref())
        .to_owned();
    (name, picks)
}

fn pick(ui: Ui<'_>, label: &str, channel: Option<String>, chosen: bool, choose: Choose) -> Pick {
    let press = ui
        .handle
        .send(move || Action::ChooseServerSetting(choose(channel.clone())));
    Pick::new(label.to_owned(), press).chosen(chosen)
}
