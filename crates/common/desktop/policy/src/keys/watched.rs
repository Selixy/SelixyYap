use selixyyap_core::keybinds::{Action, TALK_SHORTCUT, Watched};
use selixyyap_layout::{InputMode, Layout};

pub fn watched(layout: &Layout) -> Vec<Watched> {
    let talking = layout.voice.input_mode == InputMode::PushToTalk;
    let talk = layout
        .voice
        .push_to_talk_key
        .iter()
        .filter(|_| talking)
        .map(|keys| Watched {
            id: TALK_SHORTCUT.to_owned(),
            action: Action::PushToTalk,
            keys: keys.clone(),
        });
    let others = layout.keybinds.iter().filter_map(|binding| {
        let keys = binding.keys.clone().filter(|_| binding.enabled)?;
        match binding.action {
            Action::Unassigned => None,
            Action::PushToTalk if !talking => None,
            action => Some(Watched {
                id: binding.shortcut_id(),
                action,
                keys,
            }),
        }
    });
    talk.chain(others).collect()
}
