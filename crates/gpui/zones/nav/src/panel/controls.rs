use gpui::{
    ClickEvent, Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_call::{Panel, shown_audio, toggle_audio, toggle_panel};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};
use selixyyap_gpui_session::Request;

use super::AccountPanel;
use crate::common::dispatch;

struct Control {
    ids: [&'static str; 2],
    icon: Icon,
    label: &'static str,
    options: &'static str,
    deafen: bool,
}

impl AccountPanel {
    fn pair(
        &self,
        control: Control,
        (on, enabled): (bool, bool),
        cx: &mut Context<'_, Self>,
    ) -> impl IntoElement + use<> {
        let session = self.session.clone();
        let deafen = control.deafen;
        let input = !deafen;
        let button = IconButton::new(control.ids[0], control.icon)
            .size(ButtonSize::Sm)
            .plain()
            .tooltip(control.label)
            .danger(on)
            .rounded_l(px(metrics::RADIUS_SM))
            .rounded_r(px(0.))
            .disabled(!enabled)
            .on_click(move |_, _, cx| toggle_audio(&session, deafen, cx));
        let options = IconButton::new(control.ids[1], Icon::ChevronDown)
            .size(ButtonSize::Xs)
            .plain()
            .danger(on)
            .ml(px(metrics::BORDER))
            .w(px(metrics::CHEVRON_BUTTON_WIDTH))
            .h(px(metrics::BUTTON_SM))
            .rounded_l(px(0.))
            .rounded_r(px(metrics::RADIUS_SM))
            .tooltip(control.options)
            .on_click(cx.listener(move |panel, event: &ClickEvent, window, cx| {
                let session = panel.session.clone();
                let opened = (Panel::Devices { input }, event.position());
                toggle_panel(panel, &session, opened, window, cx);
            }));
        div().flex().items_center().child(button).child(options)
    }

    pub(super) fn controls(&self, cx: &mut Context<'_, Self>) -> impl IntoElement + use<> {
        let (muted, deafened) = shown_audio(&self.session, cx);
        let state = self.session.read(cx).state();
        let in_call = state.voice.active();
        let enabled = !in_call || selixyyap_call::voice_ready(&state.voice);
        let offline = !state.preview && !state.online;
        let idle = !state.busy;
        let word = |call: &'static str, join: &'static str| if in_call { call } else { join };
        let mic = Control {
            ids: ["account-mute", "account-input"],
            icon: if muted { Icon::MicOff } else { Icon::Mic },
            label: if muted {
                word(tr("common.unmute"), tr("account.join_calls_unmuted"))
            } else {
                word(tr("common.mute"), tr("account.join_calls_muted"))
            },
            options: tr("account.input_options"),
            deafen: false,
        };
        let ear = Control {
            ids: ["account-deafen", "account-output"],
            icon: if deafened {
                Icon::HeadphoneOff
            } else {
                Icon::Headphones
            },
            label: if deafened {
                word(tr("common.undeafen"), tr("account.join_calls_undeafened"))
            } else {
                word(tr("common.deafen"), tr("account.join_calls_deafened"))
            },
            options: tr("account.output_options"),
            deafen: true,
        };
        let session = self.session.clone();
        let reconnect = IconButton::new("account-reconnect", Icon::RefreshCw)
            .size(ButtonSize::Sm)
            .tooltip(tr("common.reconnect"))
            .disabled(!idle)
            .on_click(move |_, _, cx| dispatch(&session, Action::Reconnect, cx));
        let session_clone = self.session.clone();
        let settings_btn = IconButton::new("account-settings", Icon::Settings)
            .size(ButtonSize::Sm)
            .plain()
            .tooltip(tr("status.user_settings"))
            .on_click(move |_, _, cx| {
                session_clone.update(cx, |session, cx| {
                    session.ask(Request::UserSettings, cx);
                });
            });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .child(self.pair(mic, (muted, enabled), cx))
            .child(self.pair(ear, (deafened, enabled), cx))
            .child(settings_btn)
            .when(offline, |controls| controls.child(reconnect))
    }
}
