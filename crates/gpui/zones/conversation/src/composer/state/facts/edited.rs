use selixyyap_core::application::AppState;

fn shown_in(room: &str, selected: Option<&str>, aside: Option<&str>) -> bool {
    selected == Some(room) || aside == Some(room)
}

pub(super) fn edited(state: &AppState) -> Option<String> {
    state
        .edit()
        .filter(|edit| shown_in(&edit.room, state.selected.as_deref(), None))
        .map(|edit| edit.item.clone())
}

pub(super) fn edited_here_or_aside(state: &AppState) -> Option<String> {
    let aside = state.aside.as_ref().map(|aside| aside.room.as_str());
    state
        .edit()
        .filter(|edit| shown_in(&edit.room, state.selected.as_deref(), aside))
        .map(|edit| edit.item.clone())
}

#[cfg(test)]
mod tests {
    use super::shown_in;

    #[test]
    fn the_editor_opens_for_the_room_or_the_thread_beside_it() {
        assert!(shown_in("salon", Some("salon"), None));
        assert!(shown_in("fil", Some("salon"), Some("fil")));
        assert!(!shown_in("ailleurs", Some("salon"), Some("fil")));
    }
}
