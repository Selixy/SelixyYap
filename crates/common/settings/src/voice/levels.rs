use selixyyap_core::{noise, push_to_talk::MOST_RELEASE_DELAY};
use selixyyap_layout::Voice;

use crate::{Desk, VoiceChange, set_volume};

pub const SENSITIVITY_RANGE: u32 = -noise::LOWEST_SENSITIVITY as u32;

pub fn set_sensitivity(voice: &mut Voice, value: u32) -> i32 {
    let decibels = value.min(SENSITIVITY_RANGE) as i32 - SENSITIVITY_RANGE as i32;
    voice.input_sensitivity = Some(decibels);
    noise::set_sensitivity(decibels as f32);
    decibels
}

pub fn sensitivity_value(voice: &Voice) -> u32 {
    let decibels = voice
        .input_sensitivity
        .unwrap_or(noise::DEFAULT_SENSITIVITY as i32);
    let range = SENSITIVITY_RANGE as i32;
    (decibels + range).clamp(0, range) as u32
}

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
                let decibels = set_sensitivity(voice, value);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sensitivity_slider_runs_from_minus_100_to_0_decibels_as_in_discord() {
        let mut voice = Voice::default();
        assert_eq!(sensitivity_value(&voice), 40);
        assert_eq!(set_sensitivity(&mut voice, 0), -100);
        assert_eq!(set_sensitivity(&mut voice, 40), -60);
        assert_eq!(set_sensitivity(&mut voice, 100), 0);
        assert_eq!(sensitivity_value(&voice), 100);
    }
}
