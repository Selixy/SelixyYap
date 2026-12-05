use selixyyap_core::{
    application::Action,
    sounds::{Sound, SoundSet},
};

use crate::{Desk, Pref, set_sound_volume};

impl Desk<'_> {
    pub(in crate::pref) fn notify(&mut self, pref: Pref) -> Option<Pref> {
        let prefs = &mut self.layout.prefs;
        match pref {
            Pref::Notifications(on) => {
                prefs.notifications = Some(on);
                self.keep("notifications", on);
            }
            Pref::NotificationText(on) => {
                prefs.notification_text = Some(on);
                self.keep("notification_text", on);
            }
            Pref::FlashTaskbar(on) => {
                prefs.flash_taskbar = Some(on);
                self.keep("flash_taskbar", on);
            }
            Pref::MessageSound(on) => {
                prefs.message_sound = Some(on);
                self.keep("message_sound", on);
            }
            Pref::RingSound(on) => {
                prefs.ring_sound = Some(on);
                self.keep("ring_sound", on);
            }
            Pref::SelectedChannelSound(on) => {
                prefs.notify_selected_channel = on;
                self.keep("notify_selected_channel", on);
            }
            Pref::DisableAllSounds(on) => {
                prefs.disable_all_sounds = on;
                self.keep("disable_all_sounds", on);
            }
            Pref::UnreadBadge(on) => {
                prefs.disable_unread_badge = !on;
                self.keep("disable_unread_badge", !on);
            }
            Pref::MobileDelay(index) => {
                self.client
                    .dispatch(Action::AfkTimeout((index as u64 + 1) * 60));
            }
            Pref::SoundSet(index) => {
                let set = SoundSet::ALL[index.min(SoundSet::ALL.len() - 1)];
                self.layout.voice.sound_set = set;
                self.keep("sound_set", set);
                self.try_sound(Sound::ALL[0]);
            }
            Pref::SoundVolume(value, done) => {
                let kept = set_sound_volume(&mut self.layout.voice, value);
                if done {
                    self.keep("sound_volume", kept);
                    self.try_sound(Sound::Message);
                }
            }
            Pref::AdjustEach(on) => {
                self.layout.voice.adjust_each_sound = on;
                self.keep("adjust_each_sound", on);
            }
            Pref::PlaySound(index) => {
                if let Some(&sound) = Sound::ALL.get(index) {
                    self.try_sound(sound);
                }
            }
            other => return Some(other),
        }
        None
    }
}
