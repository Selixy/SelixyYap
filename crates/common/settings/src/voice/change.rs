use selixyyap_core::{
    i18n::later,
    noise::{Strength, Suppressor},
    sounds::Sound,
};

#[derive(Clone, Debug)]
pub enum VoiceChange {
    UnmuteOnJoin(bool),
    LevelVoice(bool),
    Dereverb(bool),
    WindowsEffects(bool),
    Noise(usize),
    Strength(usize),
    InputMode(usize),
    Profile(usize),
    SoundOn(Sound, bool),
    Volume(bool, u32, bool),
    Sensitivity(u32, bool),
    TalkDelay(u32, bool),
    PlaySound(Sound),
}

pub const SUPPRESSORS: [Suppressor; 3] = [
    Suppressor::DeepFilterNet,
    Suppressor::RNNoise,
    Suppressor::Off,
];

pub const STRENGTHS: [Strength; 3] = [Strength::Full, Strength::Medium, Strength::Light];

pub const SOUNDS: [(Sound, &str); 10] = [
    (Sound::Deafen, later("common.deafen")),
    (Sound::Undeafen, later("common.undeafen")),
    (Sound::Mute, later("common.mute")),
    (Sound::Unmute, later("common.unmute")),
    (Sound::Join, later("settings.sounds.user_join")),
    (Sound::Leave, later("settings.sounds.user_leave")),
    (Sound::StreamStart, later("settings.sounds.stream_started")),
    (Sound::StreamStop, later("settings.sounds.stream_stopped")),
    (Sound::ViewerJoin, later("settings.sounds.viewer_join")),
    (Sound::ViewerLeave, later("settings.sounds.viewer_leave")),
];
