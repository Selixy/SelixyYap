use selixyyap_core::{application::AppState, chat::Alert, sounds::Sound};
use selixyyap_layout::Layout;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlertPlan {
    pub sound: Option<Sound>,
    pub attention: bool,
    pub notification: Option<bool>,
}

pub fn alert_plan(alert: &Alert, focused: bool, state: &AppState, layout: &Layout) -> AlertPlan {
    let reading = focused && state.selected.as_ref() == Some(&alert.room);
    let prefs = &layout.prefs;
    let sounds = !alert.call
        && prefs.message_sound.unwrap_or(true)
        && (!reading || prefs.notify_selected_channel);
    AlertPlan {
        sound: sounds.then_some(if alert.mention {
            Sound::Mention
        } else {
            Sound::Message
        }),
        attention: !focused && !alert.call && prefs.flash_taskbar.unwrap_or(true),
        notification: (prefs.notifications.unwrap_or(true) && !focused)
            .then_some(prefs.notification_text.unwrap_or(true)),
    }
}
