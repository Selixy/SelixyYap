use selixyyap_core::{
    application::{AppState, Application, CommandRow},
    emoji::Found,
    i18n::{self, tr},
    mention,
};

use crate::Suggestions;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Commands(usize),
    Mentions(usize),
    Emoji(usize),
}

pub enum Shown<'a> {
    Commands(Vec<CommandRow>, String),
    Mentions(&'a [mention::Candidate]),
    Emoji(&'a [Found]),
}

impl Shown<'_> {
    pub fn kind(&self) -> Kind {
        match self {
            Self::Commands(rows, _) => Kind::Commands(rows.len()),
            Self::Mentions(found) => Kind::Mentions(found.len()),
            Self::Emoji(found) => Kind::Emoji(found.len()),
        }
    }
}

pub fn command_list(app: &Application) -> Option<(Vec<CommandRow>, String)> {
    let rows = app.command_rows();
    let heading = app.command_heading(&rows);
    let open = if app.state.command_draft().is_some() {
        !rows.is_empty()
    } else {
        !heading.is_empty()
    };
    open.then_some((rows, heading))
}

pub fn command_placeholder(state: &AppState) -> Option<String> {
    let command = state.command_draft()?;
    Some(match command.options.get(command.focused) {
        None => i18n::fill(tr("commands.press_enter_to_run"), &[&command.name]),
        Some(option) if option.is_attachment() => i18n::fill(
            tr("commands.press_enter_to_choose_a_file_for"),
            &[&option.name],
        ),
        Some(option) => option.description.clone(),
    })
}

impl Suggestions {
    pub fn shown(&self, app: &Application, commands: bool) -> Option<Shown<'_>> {
        if commands {
            if let Some((rows, heading)) = command_list(app) {
                return Some(Shown::Commands(rows, heading));
            }
            if app.state.command_draft().is_some() {
                return None;
            }
        }
        if self.mention_at.is_some() && !self.mentions.is_empty() {
            return Some(Shown::Mentions(&self.mentions));
        }
        (self.emoji_word.is_some() && !self.emoji.is_empty()).then_some(Shown::Emoji(&self.emoji))
    }

    pub fn pictures(&self, shown: &Shown<'_>) -> Vec<String> {
        match shown {
            Shown::Commands(rows, _) => rows.iter().filter_map(|row| row.icon.clone()).collect(),
            Shown::Mentions(found) => found
                .iter()
                .filter_map(|candidate| candidate.avatar.clone())
                .collect(),
            Shown::Emoji(_) => self.emoji_pictures.iter().flatten().cloned().collect(),
        }
    }
}
