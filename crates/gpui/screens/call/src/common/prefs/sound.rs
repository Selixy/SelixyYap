use gpui::{App, Entity};
use selixyyap_core::{
    noise::{self, Suppressor},
    sounds::Sound,
};
use selixyyap_gpui_session::Session;

use super::store::{Kept, keep};

pub(super) fn play(session: &Entity<Session>, sound: Sound, cx: &App) {
    let session = session.read(cx);
    selixyyap_desktop_policy::play(session.state(), session.layout(), sound);
}

pub(crate) fn choose_noise(session: &Entity<Session>, suppressor: Suppressor, cx: &mut App) {
    if suppressor != Suppressor::Off {
        cx.default_global::<Kept>().last_noise = suppressor;
    }
    noise::set(suppressor);
    keep(session, "noise_suppression", suppressor, cx);
}

pub(crate) fn toggle_noise(session: &Entity<Session>, cx: &mut App) {
    let last = cx.default_global::<Kept>().last_noise;
    let next = selixyyap_call::toggled_noise(noise::chosen(), last);
    choose_noise(session, next, cx);
}
