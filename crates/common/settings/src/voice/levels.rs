use selixyyap_core::push_to_talk::MOST_RELEASE_DELAY;

use crate::{Desk, VoiceChange, set_volume};

impl Desk<'_> {
    pub(super) fn level(&mut self, change: VoiceChange) {
        let voice = &mut self.layout.voice;
        match change {
            VoiceChange::Volume(input, value, done) => {
                let (key, kept) = set_volume(voice, input, value);
                if done {
                    self.keep(key, kept);
                }
            }
            VoiceChange::Sensitivity(value, done) => {
                let decibels = value as i32 - 80;
                voice.input_sensitivity = Some(decibels);
                selixyyap_core::noise::set_sensitivity(decibels as f32);
                if done {
                    self.keep("input_sensitivity", decibels);
                }
            }
            VoiceChange::TalkDelay(value, done) => {
                let delay = value.min(MOST_RELEASE_DELAY);
                voice.push_to_talk_release_delay = Some(delay);
                selixyyap_core::push_to_talk::set_release_delay(delay);
                if done {
                    self.keep("push_to_talk_release_delay", delay);
                }
            }
            VoiceChange::PlaySound(sound) => {
                self.play(sound, self.layout.voice.sound_loudness(sound));
            }
            _ => {}
        }
    }

    pub(super) fn keep_audio(&self) {
        let voice = &self.layout.voice;
        self.keep("input_profile", voice.input_profile);
        self.keep("level_voice", voice.level_voice.unwrap_or(true));
        self.keep("noise_suppression", voice.noise_suppression);
        self.keep("noise_strength", voice.noise_strength);
        self.keep("reduce_room_echo", voice.reduce_room_echo);
        self.keep(
            "windows_microphone_effects",
            voice.windows_microphone_effects,
        );
        self.keep("input_mode", voice.input_mode);
        if let Some(decibels) = voice.input_sensitivity {
            self.keep("input_sensitivity", decibels);
        }
    }
}
