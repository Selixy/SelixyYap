use gpui::{
    Context, IntoElement, ParentElement, Render, Styled, Window, div, prelude::FluentBuilder, px,
};
use selixyyap_call::device_rows;
use selixyyap_core::{i18n, i18n::tr};
use selixyyap_gpui_kit::{Scrollbar, Scroller, Separator, floating_surface, metrics};

use super::{
    DeviceMenu,
    menu::kind,
    rows::{device_items, noise_items},
};
use crate::common::{heading, note};

const WIDTH: f32 = 280.0;
const LIST_HEIGHT: f32 = 200.0;

impl Render for DeviceMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let state = self.session.read(cx).state();
        let voice = &state.voice;
        let (devices, chosen) = if self.input {
            (&voice.microphones, voice.microphone.as_deref())
        } else {
            (&voice.speakers, voice.speaker.as_deref())
        };
        let (rows, current) = device_rows(devices, chosen);
        let empty = rows.is_empty().then(|| {
            if self.input {
                tr("call.device.no_microphones_found_connect_one_then_re")
            } else {
                tr("call.device.no_speakers_found_connect_one_then_reope")
            }
        });
        let title = i18n::fill(tr("call.device.device"), &[&kind(self.input)]);
        let noise = self.input && state.discord_user.is_some();
        let list = Scroller::new("call-devices")
            .bar(Scrollbar::ThinFade)
            .max_h(px(LIST_HEIGHT))
            .children(device_items(
                &self.session,
                devices,
                rows,
                (self.input, current),
            ));
        floating_surface(cx)
            .w(px(WIDTH))
            .flex()
            .flex_col()
            .p(px(metrics::SPACE_XS))
            .gap(px(metrics::SPACE_XXS))
            .child(heading(title, cx))
            .child(list)
            .when_some(empty, |menu, empty| menu.child(note(empty, cx)))
            .child(Separator::horizontal())
            .child(div().px(px(metrics::SPACE_XS)).child(self.slider.clone()))
            .when(noise, |menu| {
                menu.child(Separator::horizontal())
                    .child(heading(tr("call.device.noise_suppression"), cx))
                    .children(noise_items(&self.session))
            })
    }
}
