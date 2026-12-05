use selixyyap_core::i18n::{Language, set_language};

use crate::Prefs;

impl Prefs {
    pub fn language(&self) -> Language {
        self.interface_language
            .as_deref()
            .and_then(Language::from_code)
            .filter(|language| language.is_offered())
            .unwrap_or_else(Language::system)
    }

    pub fn language_place(&self) -> usize {
        let language = self.language();
        Language::offered()
            .iter()
            .position(|&offered| offered == language)
            .unwrap_or(0)
    }

    pub fn apply_language(&self) {
        set_language(self.language());
        self.apply_clock();
        self.apply_spacing();
        self.apply_spelling();
    }

    pub fn apply_spelling(&self) {
        selixyyap_spell::configure(selixyyap_spell::Settings {
            enabled: self.spellcheck.unwrap_or(true),
            languages: self.spell_languages(),
            words: self.spell_words.clone(),
        });
    }

    pub fn spell_languages(&self) -> Vec<String> {
        if let Some(chosen) = &self.spell_languages {
            return chosen.clone();
        }
        let own = self.language().code().split('-').next().unwrap_or("en");
        let mut languages = vec![own.to_owned()];
        if own != "en" {
            languages.push("en".to_owned());
        }
        languages
    }
}
