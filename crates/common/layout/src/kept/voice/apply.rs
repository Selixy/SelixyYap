use selixyyap_core::{
    leveling, noise, push_to_talk, set_windows_effects,
    sounds::{self, Sound},
    stream_worker, volume,
};

use crate::{InputMode, Voice};

impl Voice {
    pub fn apply(&self) {
        leveling::set_enabled(self.level_voice.unwrap_or(true));
        noise::set(self.noise_suppression);
        noise::set_strength(self.noise_strength);
        noise::set_dereverb(self.reduce_room_echo);
        set_windows_effects(self.windows_microphone_effects);
        let sensitivity = self
            .input_sensitivity
            .unwrap_or(noise::DEFAULT_SENSITIVITY as i32)
            .clamp(noise::LOWEST_SENSITIVITY as i32, 0);
        noise::set_sensitivity(sensitivity as f32);
        push_to_talk::set_on(self.input_mode == InputMode::PushToTalk);
        push_to_talk::set_release_delay(
            self.push_to_talk_release_delay
                .unwrap_or(push_to_talk::DEFAULT_RELEASE_DELAY)
                .min(push_to_talk::MOST_RELEASE_DELAY),
        );
        self.play_volumes();
        for (person, gain) in &self.volumes {
            volume::set(volume::Kind::Voice, person, *gain);
        }
        for (person, gain) in &self.stream_volumes {
            volume::set(volume::Kind::Stream, person, *gain);
        }
        for person in &self.muted_people {
            volume::mute(person, true);
        }
        for person in &self.soundboard_muted_people {
            volume::mute_soundboard(person, true);
        }
        stream_worker::set_hardware_encoding(self.gpu_encoding.unwrap_or(true));
    }

    pub fn play_volumes(&self) {
        #[cfg(any(test, feature = "test-fixtures"))]
        let _held = super::held::unless_held();
        let gain =
            |value: Option<u8>| volume::from_slider(f32::from(value.unwrap_or(100).min(200)));
        volume::set_microphone(gain(self.microphone_volume.map(|value| value.min(100))));
        volume::set_speakers(gain(self.speaker_volume));
    }

    pub fn sound_gain(&self, sound: Sound) -> f32 {
        if self.disabled_sounds.contains(&sound) {
            return 0.0;
        }
        self.sound_loudness(sound)
    }

    pub fn sound_loudness(&self, sound: Sound) -> f32 {
        let each = self
            .each_sound
            .get(&sound)
            .copied()
            .filter(|_| self.adjust_each_sound)
            .unwrap_or(100);
        sounds::gain(self.sound_volume.unwrap_or(100)) * sounds::gain(each)
    }
}
