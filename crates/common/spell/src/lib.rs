// Spelling check by hunspell dictionaries, read by spellbook.
// Configured once from the preferences, then asked for the misspelled words of a text.
// The dictionaries load on the first check and are let go when a language is switched off.
mod checker;
mod files;
mod words;

#[cfg(test)]
mod tests;

use std::ops::Range;

pub use checker::Settings;

pub fn configure(settings: Settings) {
    checker::CHECKER.with_borrow_mut(|checker| checker.configure(settings));
}

pub fn epoch() -> u64 {
    checker::CHECKER.with_borrow(|checker| checker.epoch)
}

pub fn enabled() -> bool {
    checker::CHECKER.with_borrow(|checker| checker.enabled())
}

pub fn languages() -> Vec<String> {
    checker::CHECKER.with_borrow(|checker| checker.settings.languages.clone())
}

pub fn misspellings(text: &str, found: &mut Vec<Range<usize>>) {
    found.clear();
    checker::CHECKER.with_borrow_mut(|checker| {
        if !checker.enabled() {
            return;
        }
        checker.load();
        if checker.active().next().is_none() {
            return;
        }
        found.extend(
            words::find(text)
                .into_iter()
                .filter(|word| !checker.right(word.text))
                .map(|word| word.range),
        );
    });
}
