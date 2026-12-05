use std::path::Path;

use selixyyap_core::{application::Action, voice::Command};
use selixyyap_layout::{InputMode, Layout, store};

pub enum VoiceToggle {
    Nothing,
    Send(Action),
    OnJoin,
}

pub fn voice_toggle(in_call: bool, ready: bool, on: bool, deafen: bool) -> VoiceToggle {
    if !in_call {
        VoiceToggle::OnJoin
    } else if !ready {
        VoiceToggle::Nothing
    } else if deafen {
        VoiceToggle::Send(Action::Voice(Command::Deafen(!on)))
    } else {
        VoiceToggle::Send(Action::Voice(Command::Mute(!on)))
    }
}

pub fn toggle_voice_mode(layout: &mut Layout, root: &Path) {
    let voice = &mut layout.voice;
    voice.input_mode = match voice.input_mode {
        InputMode::PushToTalk => InputMode::VoiceActivity,
        InputMode::VoiceActivity => InputMode::PushToTalk,
    };
    selixyyap_core::push_to_talk::set_on(voice.input_mode == InputMode::PushToTalk);
    store(root, "input_mode", voice.input_mode);
}
