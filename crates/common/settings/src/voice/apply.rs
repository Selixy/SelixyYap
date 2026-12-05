use selixyyap_layout::{InputMode, InputProfile};

use crate::{Desk, Effect, SUPPRESSORS, STRENGTHS, VoiceChange};

impl Desk<'_> {
    pub fn voice(&mut self, change: VoiceChange) {
        let voice = &mut self.layout.voice;
        match change {
            VoiceChange::UnmuteOnJoin(on) => {
                self.layout.unmute_on_join = Some(on);
                self.keep("unmute_on_join", on);
            }
            VoiceChange::LevelVoice(on) => {
                voice.level_voice = Some(on);
                selixyyap_core::leveling::set_enabled(on);
                self.keep("level_voice", on);
            }
            VoiceChange::Dereverb(on) => {
                voice.reduce_room_echo = on;
                selixyyap_core::noise::set_dereverb(on);
                self.keep("reduce_room_echo", on);
            }
            VoiceChange::WindowsEffects(on) => {
                voice.windows_microphone_effects = on;
                selixyyap_core::set_windows_effects(on);
                self.keep("windows_microphone_effects", on);
            }
            VoiceChange::Noise(index) => {
                let suppressor = SUPPRESSORS[index.min(2)];
                voice.noise_suppression = suppressor;
                selixyyap_core::noise::set(suppressor);
                self.keep("noise_suppression", suppressor);
                self.tell(Effect::Noise);
            }
            VoiceChange::Strength(index) => {
                let strength = STRENGTHS[index.min(2)];
                voice.noise_strength = strength;
                selixyyap_core::noise::set_strength(strength);
                self.keep("noise_strength", strength);
            }
            VoiceChange::InputMode(index) => {
                let mode = if index == 1 {
                    InputMode::PushToTalk
                } else {
                    InputMode::VoiceActivity
                };
                voice.input_mode = mode;
                selixyyap_core::push_to_talk::set_on(mode == InputMode::PushToTalk);
                self.keep("input_mode", mode);
                self.tell(Effect::Keybinds);
            }
            VoiceChange::Profile(index) => {
                voice.choose_profile(InputProfile::ALL[index.min(2)]);
                voice.apply();
                self.keep_audio();
                self.tell(Effect::Noise);
                self.tell(Effect::Keybinds);
            }
            VoiceChange::SoundOn(sound, on) => {
                if on {
                    voice.disabled_sounds.remove(&sound);
                } else {
                    voice.disabled_sounds.insert(sound);
                }
                self.keep("disabled_sounds", &self.layout.voice.disabled_sounds);
            }
            other => self.level(other),
        }
    }
}
