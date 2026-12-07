use std::collections::{BTreeMap, BTreeSet};

use selixyyap_core::{
    keybinds::Shortcut,
    noise::{Strength, Suppressor},
    sounds::{Sound, SoundSet},
};

const STUDIO_SENSITIVITY: i32 = -84;

#[derive(Default, serde::Deserialize)]
#[serde(default)]
pub struct Voice {
    pub level_voice: Option<bool>,
    pub noise_suppression: Suppressor,
    pub noise_strength: Strength,
    pub reduce_room_echo: bool,
    pub windows_microphone_effects: bool,
    pub input_sensitivity: Option<i32>,
    pub input_mode: InputMode,
    pub push_to_talk_key: Option<Shortcut>,
    pub push_to_talk_release_delay: Option<u32>,
    pub microphone_volume: Option<u8>,
    pub speaker_volume: Option<u8>,
    pub volumes: BTreeMap<String, f32>,
    pub stream_volumes: BTreeMap<String, f32>,
    pub muted_people: BTreeSet<String>,
    pub soundboard_muted_people: BTreeSet<String>,
    pub gpu_encoding: Option<bool>,
    pub sound_set: SoundSet,
    pub sound_volume: Option<u8>,
    pub adjust_each_sound: bool,
    pub each_sound: BTreeMap<Sound, u8>,
    pub disabled_sounds: BTreeSet<Sound>,
    pub input_profile: InputProfile,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputProfile {
    VoiceIsolation,
    Studio,
    #[default]
    Custom,
}

impl InputProfile {
    pub const ALL: [Self; 3] = [Self::VoiceIsolation, Self::Studio, Self::Custom];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputMode {
    #[default]
    VoiceActivity,
    PushToTalk,
}

impl Voice {
    pub fn choose_profile(&mut self, profile: InputProfile) {
        self.input_profile = profile;
        match profile {
            InputProfile::VoiceIsolation => {
                self.level_voice = Some(true);
                self.noise_suppression = Suppressor::DeepFilterNet;
                self.noise_strength = Strength::Full;
                self.windows_microphone_effects = false;
            }
            InputProfile::Studio => {
                self.input_mode = InputMode::VoiceActivity;
                self.input_sensitivity = Some(STUDIO_SENSITIVITY);
                self.level_voice = Some(false);
                self.noise_suppression = Suppressor::Off;
                self.reduce_room_echo = false;
                self.windows_microphone_effects = false;
            }
            InputProfile::Custom => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_studio_profile_sets_discords_studio_threshold() {
        let mut voice = Voice::default();
        voice.choose_profile(InputProfile::Studio);
        assert_eq!(voice.input_sensitivity, Some(-84));
    }
}
