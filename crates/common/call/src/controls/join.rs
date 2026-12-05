use selixyyap_core::{application::Action, sounds::Sound, voice};

pub fn joins_muted(unmute_on_join: Option<bool>, deafen_on_join: bool) -> bool {
    !unmute_on_join.unwrap_or(true) || deafen_on_join
}

pub fn on_ready(
    voice: &voice::State,
    unmute_on_join: Option<bool>,
    deafen_on_join: bool,
) -> Option<Action> {
    if deafen_on_join {
        (!voice.deafened).then_some(Action::DeafenOnJoin)
    } else {
        (unmute_on_join.unwrap_or(true) && voice.muted).then_some(Action::UnmuteOnJoin)
    }
}

pub fn toggle_on_join(
    unmute_on_join: &mut Option<bool>,
    deafen_on_join: &mut bool,
    deafen: bool,
) -> Sound {
    if deafen {
        *deafen_on_join = !*deafen_on_join;
        if *deafen_on_join {
            Sound::Deafen
        } else {
            Sound::Undeafen
        }
    } else if *deafen_on_join {
        (*deafen_on_join, *unmute_on_join) = (false, Some(true));
        Sound::Undeafen
    } else {
        let unmute = !unmute_on_join.unwrap_or(true);
        *unmute_on_join = Some(unmute);
        if unmute { Sound::Unmute } else { Sound::Mute }
    }
}
