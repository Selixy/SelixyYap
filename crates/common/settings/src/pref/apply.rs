use selixyyap_core::{i18n::Language, sounds::Sound};

use crate::{Desk, Effect, Pref};

impl Desk<'_> {
    pub fn pref(&mut self, pref: Pref) -> Option<Pref> {
        match pref {
            Pref::Language(place) => self.language(place),
            Pref::EachSound(index, value, done) => self.each_sound(index, value, done),
            other => {
                let other = self.chat(other)?;
                let other = self.people(other)?;
                let other = self.notify(other)?;
                return self.system(other);
            }
        }
        None
    }

    fn language(&mut self, place: usize) {
        let Some(language) = Language::offered().get(place).copied() else {
            return;
        };
        let prefs = &mut self.layout.prefs;
        prefs.interface_language = Some(language.code().to_owned());
        prefs.settle_clock();
        prefs.apply_language();
        self.keep("interface_language", language.code());
        self.tell(Effect::Language);
    }

    fn each_sound(&mut self, index: usize, value: u32, done: bool) {
        let Some(&sound) = Sound::ALL.get(index) else {
            return;
        };
        let each = &mut self.layout.voice.each_sound;
        if value >= 100 {
            each.remove(&sound);
        } else {
            each.insert(sound, value as u8);
        }
        if done {
            self.keep("each_sound", &self.layout.voice.each_sound);
            self.try_sound(sound);
        }
    }

    pub fn try_sound(&self, sound: Sound) {
        self.play(sound, self.layout.voice.sound_gain(sound));
    }
}
