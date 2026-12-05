use std::path::Path;

use selixyyap_core::{application::Action, sounds::Sound, voice};
use selixyyap_layout::{Layout, store};

pub fn join_action(layout: &Layout, voice: &voice::State) -> Option<Action> {
    selixyyap_call::on_ready(voice, layout.unmute_on_join, layout.deafen_on_join)
}

pub fn toggle_on_join(layout: &mut Layout, root: &Path, deafen: bool) -> Sound {
    let sound = selixyyap_call::toggle_on_join(
        &mut layout.unmute_on_join,
        &mut layout.deafen_on_join,
        deafen,
    );
    store(root, "deafen_on_join", layout.deafen_on_join);
    store(root, "unmute_on_join", layout.unmute_on_join);
    sound
}
