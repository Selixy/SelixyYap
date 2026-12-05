use gpui::{ClickEvent, Context, Div, Entity, ParentElement, Stateful, Styled, Window, div, px};
use selixyyap_call::{can_share, voice_ready};
use selixyyap_core::{
    i18n::tr,
    voice::{CameraPhase, Command, Phase},
};
use selixyyap_gpui_kit::{Icon, Theme, color, metrics, theme};
use selixyyap_gpui_session::Session;

use crate::{
    common::{command, round_button},
    panels::{Panel, camera_look, toggle_panel},
    screen::stage::CallStage,
};

fn toggle(
    session: &Entity<Session>,
    (id, look): (&'static str, (Icon, &'static str)),
    (chosen, on): (Command, bool),
    (ready, colors): (bool, &Theme),
) -> Stateful<Div> {
    let ground = if on { colors.active } else { colors.raised };
    let session = session.clone();
    let click = ready.then_some(move |_: &ClickEvent, _: &mut Window, cx: &mut gpui::App| {
        command(&session, chosen.clone(), cx);
    });
    let ink = color(colors.text);
    round_button(id, look, (color(ground), ink), click)
}

fn opener(
    (id, look): (&'static str, (Icon, &'static str)),
    panel: Panel,
    (ready, colors): (bool, &Theme),
    cx: &mut Context<'_, CallStage>,
) -> Stateful<Div> {
    let click = cx.listener(move |stage, event: &ClickEvent, window, cx| {
        let session = stage.session.clone();
        let opened = (panel.clone(), event.position());
        toggle_panel(stage, &session, opened, window, cx);
    });
    let ground = (color(colors.raised), color(colors.text));
    round_button(id, look, ground, ready.then_some(click))
}

pub(in crate::screen::stage) fn controls(
    session: &Entity<Session>,
    cx: &mut Context<'_, CallStage>,
) -> Div {
    let colors = theme(cx);
    let state = session.read(cx).state();
    let voice = &state.voice;
    let ready = voice_ready(voice);
    let (muted, deafened) = (voice.muted, voice.deafened);
    let filming = voice.camera_phase != CameraPhase::Off;
    let camera = voice.can_film.then(|| camera_look(voice));
    let board = voice.soundboard.is_some();
    let sharing = voice.sharing.is_some();
    let shares = can_share(state) || sharing;
    let leaving = voice.phase == Phase::Leaving;
    let how = (ready, &colors);
    let mic = if muted {
        (Icon::MicOff, tr("common.unmute"))
    } else {
        (Icon::Mic, tr("common.mute"))
    };
    let ear = if deafened {
        (Icon::HeadphoneOff, tr("common.undeafen"))
    } else {
        (Icon::Headphones, tr("common.deafen"))
    };
    let mute = (Command::Mute(!muted), muted);
    let deafen = (Command::Deafen(!deafened), deafened);
    let mut row = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(metrics::SPACE_SM))
        .p(px(metrics::SPACE_MD))
        .child(toggle(session, ("call-mute", mic), mute, how))
        .child(toggle(session, ("call-deafen", ear), deafen, how));
    if board {
        let look = (Icon::Soundboard, tr("common.open_soundboard"));
        row = row.child(opener(("call-board", look), Panel::Soundboard, how, cx));
    }
    if let Some(look) = camera {
        let film = (Command::Video(!filming), filming);
        row = row.child(toggle(session, ("call-camera", look), film, how));
    }
    if sharing {
        let look = (Icon::ScreenShareOff, tr("common.stop_sharing"));
        let stop = (Command::StopLive, true);
        row = row.child(toggle(session, ("call-stop-share", look), stop, how));
    } else if shares {
        let look = (Icon::ScreenShare, tr("common.share_your_screen"));
        row = row.child(opener(("call-share", look), Panel::Share, how, cx));
    }
    let session = session.clone();
    let leave = (!leaving).then_some(move |_: &ClickEvent, _: &mut Window, cx: &mut gpui::App| {
        command(&session, Command::Leave, cx);
    });
    let look = (Icon::PhoneOff, tr("common.leave_voice"));
    let ground = (color(colors.danger), color(colors.on_danger));
    row.child(round_button("call-leave", look, ground, leave))
}
