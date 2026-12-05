use gpui::{
    Context, IntoElement, ParentElement, Render, Styled, Window, div, prelude::FluentBuilder, px,
};
use selixyyap_core::{
    application::{Action, AppState},
    i18n::tr,
    network::Network,
    voice::{Command, Phase},
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Icon, IconButton, color, metrics, theme};
use selixyyap_look::clock_text;

use super::{
    VoiceDock,
    rows::{ROW, head, sharing},
};
use crate::{
    common::{command, dispatch},
    panels::popup_layer,
};

const MESSAGE_ROW: f32 = 36.0;

pub fn dock_height(state: &AppState) -> f32 {
    let voice = &state.voice;
    if !voice.active() && voice.error.is_none() {
        return 0.0;
    }
    let message = voice.error.is_some() || voice.warning.is_some();
    let offered = voice.soundboard.is_some() || voice.can_film || voice.sharing.is_some();
    let buttons = voice.active() && (offered || selixyyap_call::can_share(state));
    let rows = [
        (true, ROW),
        (voice.sharing.is_some(), ROW),
        (buttons, metrics::BUTTON_SM),
        (message, MESSAGE_ROW),
        (!voice.active(), metrics::BUTTON_SM),
    ];
    let shown = rows.into_iter().filter(|(shown, _)| *shown);
    let tall: f32 = shown.map(|(_, height)| height + metrics::SPACE_XXS).sum();
    tall + 2.0 * metrics::SPACE_XS
}

impl Render for VoiceDock {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let state = self.session.read(cx).state();
        let height = dock_height(state);
        if height <= 0.0 {
            return div();
        }
        let voice = &state.voice;
        let active = voice.active();
        let leaving = voice.phase == Phase::Leaving;
        let discord = voice
            .room
            .as_deref()
            .is_some_and(|room| Network::of(room) == Network::Discord);
        let said = voice.error.clone().or_else(|| voice.warning.clone());
        let elapsed = self.since.as_ref();
        let elapsed = elapsed.map(|(_, since)| clock_text(since.elapsed().as_secs()));
        let session = self.session.clone();
        let leave = IconButton::new("call-dock-leave", Icon::PhoneOff)
            .size(ButtonSize::Sm)
            .tooltip(tr("common.leave_voice"))
            .disabled(leaving)
            .on_click(move |_, _, cx| command(&session, Command::Leave, cx));
        let session = self.session.clone();
        let dismiss = Button::new("call-dock-dismiss", tr("common.dismiss"))
            .kind(ButtonKind::Secondary)
            .size(ButtonSize::Sm)
            .on_click(move |_, _, cx| dispatch(&session, Action::DismissVoiceError, cx));
        let top = head(&self.session, elapsed, cx)
            .when(active && discord, |top| top.child(self.noise()))
            .when(active, |top| top.child(leave));
        let shared = sharing(&self.session, cx);
        let buttons = active.then(|| self.buttons(cx)).flatten();
        let words = said.map(|said| {
            div()
                .flex_none()
                .h(px(MESSAGE_ROW))
                .overflow_hidden()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .text_color(color(theme(cx).secondary))
                .child(said)
        });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .h(px(height))
            .p(px(metrics::SPACE_XS))
            .gap(px(metrics::SPACE_XXS))
            .child(top)
            .children(shared)
            .children(buttons)
            .children(words)
            .when(!active, |dock| dock.child(div().flex().child(dismiss)))
            .children(popup_layer(self, cx))
    }
}
