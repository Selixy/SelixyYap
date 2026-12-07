use std::{cmp::Reverse, collections::HashMap};

use selixyyap_words::{Completion, Words};

const CORRECTIONS: [(&str, &str); 2] = [("enfe", "enfants"), ("ortograp", "orthographe")];

#[derive(Default)]
pub(crate) struct Fake {
    lists: Vec<(&'static str, &'static str)>,
    pairs: HashMap<String, Vec<String>>,
    learned: Vec<String>,
}

impl Fake {
    pub(crate) fn with(lists: &[(&'static str, &'static str)]) -> Self {
        Self {
            lists: lists.to_vec(),
            ..Self::default()
        }
    }

    fn matching(&self, typed: &str, before: &str, languages: &[&String]) -> Vec<String> {
        let said: Vec<&str> = before.split(|c: char| !c.is_alphabetic()).collect();
        let list = |code: &String| {
            let found = self.lists.iter().find(|(known, _)| known == code);
            found.map_or("", |(_, words)| words).lines()
        };
        let mut order = languages.to_vec();
        order.sort_by_key(|code| Reverse(list(code).filter(|word| said.contains(word)).count()));
        let lower = typed.to_lowercase();
        let mut words: Vec<String> = order
            .iter()
            .flat_map(|code| list(code))
            .filter(|word| word.starts_with(&lower) && *word != lower)
            .map(str::to_owned)
            .collect();
        for (slip, word) in CORRECTIONS {
            if lower == slip && !words.iter().any(|known| known == word) {
                words.insert(0, word.to_owned());
            }
        }
        for word in &self.learned {
            if word.to_lowercase().starts_with(&lower) && !words.contains(word) {
                words.insert(0, word.clone());
            }
        }
        words
    }
}

impl Words for Fake {
    fn suggest(
        &mut self,
        text: &str,
        caret: usize,
        languages: &[String],
        forced: Option<&str>,
    ) -> Option<Completion> {
        let before = &text[..caret];
        let start = before
            .rfind(|c: char| !c.is_alphabetic())
            .map_or(0, |at| at + 1);
        let typed = &before[start..];
        let mut words = if typed.is_empty() {
            let last = before.trim_end().rsplit(' ').next()?.to_lowercase();
            self.pairs
                .get(&last)
                .filter(|_| before.ends_with(' '))?
                .clone()
        } else if typed.chars().count() < 2 || before[..start].ends_with(':') {
            return None;
        } else {
            let wanted: Vec<&String> = languages
                .iter()
                .filter(|code| forced.is_none_or(|only| code.as_str() == only))
                .collect();
            self.matching(typed, &before[..start], &wanted)
        };
        words.truncate(3);
        (!words.is_empty()).then_some(Completion {
            range: start..caret,
            words,
        })
    }

    fn learn(&mut self, text: &str) {
        let words: Vec<&str> = text
            .split(|c: char| !c.is_alphabetic())
            .filter(|word| !word.is_empty())
            .collect();
        for pair in words.windows(2) {
            let next = self.pairs.entry(pair[0].to_lowercase()).or_default();
            if !next.contains(&pair[1].to_lowercase()) {
                next.push(pair[1].to_lowercase());
            }
        }
        let long = words.iter().filter(|word| word.chars().count() > 2);
        self.learned.extend(long.map(|word| (*word).to_owned()));
    }
}
