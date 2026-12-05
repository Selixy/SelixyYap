use gpui::{AppContext, Context, DismissEvent, Entity, EventEmitter, Subscription};
use selixyyap_core::{i18n, i18n::tr, voice::Command};
use selixyyap_gpui_session::Session;

use crate::common::{
    Slider, SliderEvent, command, device_volume, observe_prefs, set_device_volume,
};

pub(crate) struct DeviceMenu {
    pub(super) session: Entity<Session>,
    pub(super) input: bool,
    pub(super) slider: Entity<Slider>,
    _follows: [Subscription; 3],
}

impl EventEmitter<DismissEvent> for DeviceMenu {}

pub(super) fn kind(input: bool) -> &'static str {
    if input {
        tr("call.device.input")
    } else {
        tr("call.device.output")
    }
}

impl DeviceMenu {
    pub(crate) fn new(session: Entity<Session>, input: bool, cx: &mut Context<'_, Self>) -> Self {
        command(&session, Command::Devices, cx);
        let label = i18n::fill(tr("call.device.volume"), &[&kind(input)]);
        let value = device_volume(input);
        let slider = cx.new(|_| Slider::new(label, value, selixyyap_call::MOST_VOLUME));
        let moved = cx.subscribe(&slider, |menu, _, event, cx| {
            let (value, done) = match event {
                SliderEvent::Moved(value) => (*value, false),
                SliderEvent::Released(value) => (*value, true),
            };
            set_device_volume(&menu.session, menu.input, value, done, cx);
        });
        let follows = [
            cx.observe(&session, |_, _, cx| cx.notify()),
            observe_prefs(cx),
            moved,
        ];
        Self {
            session,
            input,
            slider,
            _follows: follows,
        }
    }
}
