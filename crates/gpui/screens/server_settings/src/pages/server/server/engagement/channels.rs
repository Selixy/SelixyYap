use gpui::{AnyElement, ElementId};
use selixyyap_core::application::{Action, SettingsChoice};

use crate::common::{Pick, Ui, select};

type Choose = fn(Option<String>) -> SettingsChoice;

pub(super) fn channel_select(
    ui: Ui<'_>,
    id: impl Into<ElementId>,
    (none, channels, chosen): (&'static str, &[(String, String)], Option<&str>),
    choose: Choose,
) -> AnyElement {
    let mut picks = vec![pick(ui, none, None, chosen.is_none(), choose)];
    for (channel, name) in channels {
        let is = chosen == Some(channel.as_str());
        picks.push(pick(ui, name, Some(channel.clone()), is, choose));
    }
    let shown = picks
        .iter()
        .find(|pick| pick.chosen)
        .map_or(none, |pick| pick.label.as_ref())
        .to_owned();
    select(ui, id, shown, picks)
}

fn pick(ui: Ui<'_>, label: &str, channel: Option<String>, chosen: bool, choose: Choose) -> Pick {
    let press = ui
        .handle
        .send(move || Action::ChooseServerSetting(choose(channel.clone())));
    Pick::new(label.to_owned(), press).chosen(chosen)
}
