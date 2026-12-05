use std::collections::BTreeMap;

use gpui::{App, Context, Entity, Global, Subscription};
use selixyyap_gpui_session::Session;
use serde::Serialize;

#[derive(Default)]
pub(super) struct Kept {
    pub(super) join: Option<(Option<bool>, bool)>,
    pub(super) last_noise: selixyyap_core::noise::Suppressor,
    pub(super) volumes: [BTreeMap<String, Option<f32>>; 2],
    pub(super) muted: [BTreeMap<String, bool>; 2],
}

impl Global for Kept {}

pub(super) fn keep(session: &Entity<Session>, key: &str, value: impl Serialize, cx: &App) {
    let session = session.read(cx);
    if !session.offline() {
        selixyyap_layout::store(session.root(), key, value);
    }
}

pub fn observe_prefs<T: 'static>(cx: &mut Context<'_, T>) -> Subscription {
    cx.observe_global::<Kept>(|_, cx| cx.notify())
}
