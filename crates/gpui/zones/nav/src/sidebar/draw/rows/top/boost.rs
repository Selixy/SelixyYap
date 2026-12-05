// La barre « Objectif de Boost » en haut d'un serveur dont la barre de boosts est affichée.

use gpui::{AnyElement, App, IntoElement};
use selixyyap_core::{chat::SettingsSection, i18n::tr};
use selixyyap_gpui_kit::ProgressBar;

use super::row::open_settings;
use crate::sidebar::draw::rows::Hands;

const BOOST_GOAL: u32 = 33;

pub(crate) fn boost_row(boosts: u32, hands: &Hands, _cx: &App) -> AnyElement {
    let hands = hands.clone();
    let value = tr("sidebar.top.0_1_boosts")
        .replace("{0}", &boosts.to_string())
        .replace("{1}", &BOOST_GOAL.to_string());
    ProgressBar::new("boost-bar", boosts as f32 / BOOST_GOAL as f32)
        .title(tr("sidebar.top.boost_goal"))
        .value(value)
        .on_click(move |_, _, cx| {
            open_settings(&hands.session, &hands.view, SettingsSection::BoostPerks, cx);
        })
        .into_any_element()
}
