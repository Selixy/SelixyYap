use std::path::PathBuf;

use selixyyap_core::{
    application::{Action, AppState},
    chat::{MAX_FILES, Refusal},
};

pub fn takes_files(state: &AppState, aside: bool) -> bool {
    let (can_attach, staged) = if aside {
        (state.aside_can_attach(), state.aside_staged())
    } else {
        (state.can_attach(), state.staged())
    };
    can_attach || staged.len() >= MAX_FILES
}

pub fn drop_files(state: &AppState, aside: bool, paths: Vec<PathBuf>) -> Result<Action, Refusal> {
    let (can_attach, refusal) = if aside {
        (state.aside_can_attach(), state.aside_drop_refusal(&paths))
    } else {
        (state.can_attach(), state.drop_refusal(&paths))
    };
    if let Some(refusal) = refusal.filter(|_| can_attach) {
        return Err(refusal);
    }
    Ok(if aside {
        Action::StageAside(paths)
    } else {
        Action::Stage(paths)
    })
}
