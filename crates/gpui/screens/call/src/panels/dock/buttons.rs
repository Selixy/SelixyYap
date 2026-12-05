use gpui::{ClickEvent, Context, IntoElement, ParentElement, Styled, div, px};
use selixyyap_call::{can_share, voice_ready};
use selixyyap_core::{
    i18n::tr,
    voice::{CameraPhase, Command, SharePhase, State},
};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};

use super::VoiceDock;
use crate::{
    common::{command, toggle_noise},
    panels::{Panel, toggle_panel},
};

pub(crate) fn camera_look(voice: &State) -> (Icon, &'static str) {
    match voice.camera_phase {
        CameraPhase::Off => (Icon::VideoOff, tr("common.turn_on_camera")),
        CameraPhase::Starting => (Icon::Video, tr("common.starting_camera")),
        CameraPhase::On => (Icon::Video, tr("common.turn_off_camera")),
    }
}

impl VoiceDock {
    fn opener(
        &self,
        (id, icon, label): (&'static str, Icon, &'static str),
        panel: Panel,
        cx: &mut Context<'_, Self>,
    ) -> IconButton {
        IconButton::new(id, icon)
            .size(ButtonSize::Sm)
            .tooltip(label)
            .on_click(cx.listener(move |dock, event: &ClickEvent, window, cx| {
                let session = dock.session.clone();
                let opened = (panel.clone(), event.position());
                toggle_panel(dock, &session, opened, window, cx);
            }))
    }

    pub(super) fn buttons(&self, cx: &mut Context<'_, Self>) -> Option<impl IntoElement + use<>> {
        let state = self.session.read(cx).state();
        let voice = &state.voice;
        let ready = voice_ready(voice);
        let sharing = voice.sharing.as_ref().map(|sharing| sharing.phase);
        let share = can_share(state) || sharing.is_some();
        let board = voice.soundboard.is_some();
        let camera = voice
            .can_film
            .then(|| (camera_look(voice), voice.camera_phase));
        if !(board || share || camera.is_some()) {
            return None;
        }
        let mut row = div().flex().flex_none().gap(px(metrics::SPACE_XS));
        if board {
            let label = tr("common.open_soundboard");
            let face = ("call-dock-sounds", Icon::Soundboard, label);
            let button = self.opener(face, Panel::Soundboard, cx);
            row = row.child(button.disabled(!ready));
        }
        if let Some(((icon, label), phase)) = camera {
            let session = self.session.clone();
            let on = phase == CameraPhase::Off;
            let button = IconButton::new("call-dock-camera", icon)
                .size(ButtonSize::Sm)
                .tooltip(label)
                .selected(!on)
                .disabled(!ready)
                .on_click(move |_, _, cx| command(&session, Command::Video(on), cx));
            row = row.child(button);
        }
        if share {
            let label = if sharing.is_some() {
                tr("call.dock.switch_screen_or_window")
            } else {
                tr("common.share_your_screen")
            };
            let busy = sharing.is_some_and(|phase| phase != SharePhase::Live);
            let face = ("call-dock-share", Icon::ScreenShare, label);
            let button = self.opener(face, Panel::Share, cx);
            let button = button.selected(sharing.is_some());
            row = row.child(button.disabled(!ready || busy));
        }
        Some(row)
    }

    pub(super) fn noise(&self) -> IconButton {
        let on = selixyyap_core::noise::chosen() != selixyyap_core::noise::Suppressor::Off;
        let (icon, label) = if on {
            (Icon::NoiseBars, tr("call.dock.turn_off_noise_suppression"))
        } else {
            (
                Icon::NoiseBarsOff,
                tr("call.dock.turn_on_noise_suppression"),
            )
        };
        let session = self.session.clone();
        IconButton::new("call-dock-noise", icon)
            .size(ButtonSize::Sm)
            .tooltip(label)
            .on_click(move |_, _, cx| toggle_noise(&session, cx))
    }
}
