// The loaded dictionaries and the settings that choose among them.
use std::{cell::RefCell, collections::HashSet};

use spellbook::Dictionary;

use crate::files;

#[derive(Clone, Debug, Default)]
pub struct Settings {
    pub enabled: bool,
    pub languages: Vec<String>,
    pub words: Vec<String>,
}

#[derive(Default)]
pub(crate) struct Checker {
    pub(crate) settings: Settings,
    dictionaries: Vec<(String, Dictionary)>,
    missing: HashSet<String>,
    pub(crate) epoch: u64,
}

thread_local! {
    pub(crate) static CHECKER: RefCell<Checker> = RefCell::new(Checker::default());
}

impl Checker {
    pub(crate) fn configure(&mut self, settings: Settings) {
        self.dictionaries
            .retain(|(code, _)| settings.languages.contains(code));
        self.missing.clear();
        self.settings = settings;
        self.epoch += 1;
    }

    pub(crate) fn enabled(&self) -> bool {
        self.settings.enabled && !self.settings.languages.is_empty()
    }

    pub(crate) fn load(&mut self) {
        for code in self.settings.languages.clone() {
            let known = self.dictionaries.iter().any(|(known, _)| *known == code);
            if known || self.missing.contains(&code) {
                continue;
            }
            let read = files::read(&code);
            match read.and_then(|(rules, words)| Dictionary::new(&rules, &words).ok()) {
                Some(dictionary) => self.dictionaries.push((code, dictionary)),
                None => {
                    self.missing.insert(code);
                }
            }
        }
    }

    pub(crate) fn active(&self) -> impl Iterator<Item = &(String, Dictionary)> {
        self.dictionaries
            .iter()
            .filter(|(code, _)| self.settings.languages.contains(code))
    }

    fn knows(&self, word: &str) -> bool {
        self.settings
            .words
            .iter()
            .any(|own| own.eq_ignore_ascii_case(word) || own.to_lowercase() == word.to_lowercase())
            || self.active().any(|(_, dictionary)| dictionary.check(word))
    }

    pub(crate) fn right(&self, word: &str) -> bool {
        if self.knows(word) {
            return true;
        }
        let mut parts = word.split(['\'', '\u{2019}', '-']).peekable();
        let compound = parts.clone().count() > 1;
        compound && parts.all(|part| part.chars().count() < 2 || self.knows(part))
    }
}
