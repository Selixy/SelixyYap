use selixyyap_core::application::{Action, AppState};

use crate::{Dispatcher, Suggestions};

pub fn missing_command_file(state: &AppState) -> Option<usize> {
    let command = state.command_draft()?;
    let focused = command.focused;
    command
        .options
        .get(focused)
        .is_some_and(|option| option.is_attachment() && option.file.is_none())
        .then_some(focused)
}

pub fn next_command_option(state: &AppState, back: bool) -> Option<usize> {
    let command = state.command_draft()?;
    let count = command.options.len();
    if count == 0 {
        return None;
    }
    Some(if back {
        (command.focused + count - 1) % count
    } else {
        (command.focused + 1) % count
    })
}

pub fn close_command(to: &mut impl Dispatcher, back: bool) -> bool {
    let state = &to.app().state;
    if state.command_draft().is_none() && state.slash_query().is_none() {
        return false;
    }
    if back
        && state
            .command_draft()
            .is_none_or(|command| command.focused != 0)
    {
        return false;
    }
    to.send(Action::CloseCommand(back));
    true
}

impl Suggestions {
    pub fn focus_option(&mut self, to: &mut impl Dispatcher, index: usize) {
        self.set_index(0);
        to.send(Action::FocusCommandOption(index));
    }
}
