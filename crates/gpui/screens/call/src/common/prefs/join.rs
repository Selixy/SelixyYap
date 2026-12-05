use gpui::{App, Entity};
use selixyyap_desktop_policy::{VoiceToggle, voice_toggle};
use selixyyap_gpui_session::Session;

use super::{
    play,
    store::{Kept, keep},
};
use crate::common::dispatch;

pub(crate) fn join_prefs(session: &Entity<Session>, cx: &App) -> (Option<bool>, bool) {
    cx.try_global::<Kept>()
        .and_then(|kept| kept.join)
        .unwrap_or_else(|| {
            let layout = session.read(cx).layout();
            (layout.unmute_on_join, layout.deafen_on_join)
        })
}

pub(crate) fn joins_muted(session: &Entity<Session>, cx: &App) -> bool {
    let (unmute, deafen) = join_prefs(session, cx);
    selixyyap_call::joins_muted(unmute, deafen)
}

pub(super) fn toggle_join(session: &Entity<Session>, deafen: bool, cx: &mut App) {
    let (mut unmute, mut deafened) = join_prefs(session, cx);
    let sound = selixyyap_call::toggle_on_join(&mut unmute, &mut deafened, deafen);
    cx.default_global::<Kept>().join = Some((unmute, deafened));
    keep(session, "unmute_on_join", unmute, cx);
    keep(session, "deafen_on_join", deafened, cx);
    play(session, sound, cx);
}

pub fn shown_audio(session: &Entity<Session>, cx: &App) -> (bool, bool) {
    let voice = &session.read(cx).state().voice;
    if voice.active() {
        return (voice.muted, voice.deafened);
    }
    let (_, deafen) = join_prefs(session, cx);
    (joins_muted(session, cx), deafen)
}

pub fn toggle_audio(session: &Entity<Session>, deafen: bool, cx: &mut App) {
    let voice = &session.read(cx).state().voice;
    let on = if deafen { voice.deafened } else { voice.muted };
    let ready = selixyyap_call::voice_ready(voice);
    match voice_toggle(voice.active(), ready, on, deafen) {
        VoiceToggle::Send(action) => dispatch(session, action, cx),
        VoiceToggle::OnJoin => toggle_join(session, deafen, cx),
        VoiceToggle::Nothing => {}
    }
}
