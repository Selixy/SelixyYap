use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use selixyyap_plugins::{Capability, Offers, data_folder};
use serde_json::Map;

use super::process::{Process, START};
use crate::host::{Completion, Words, completion, emoji_list, learn_fields, suggest_fields};

const ANSWER: Duration = Duration::from_millis(250);

impl Words for Process {
    fn suggest(
        &mut self,
        text: &str,
        caret: usize,
        languages: &[String],
        forced: Option<&str>,
    ) -> Option<Completion> {
        let wait = if self.warm { ANSWER } else { START };
        let fields = suggest_fields(text, caret, languages, forced);
        let answer = self.ask("suggest", fields, wait)?;
        self.warm = true;
        completion(&answer)
    }

    fn learn(&mut self, text: &str) {
        self.ask("learn", learn_fields(text), START);
    }
}

pub fn plugin_emojis(root: &Path, offers: &Offers) -> Vec<(String, PathBuf)> {
    let offering = offers
        .iter()
        .filter(|offer| offer.capabilities.contains(&Capability::Emojis));
    offering
        .flat_map(|offer| {
            let data = data_folder(root, &offer.id);
            match Process::start(&offer.binary, &data, &offer.capabilities) {
                Ok(mut process) => process
                    .ask("emojis", Map::new(), START)
                    .map(|answer| emoji_list(&answer, &data))
                    .unwrap_or_default(),
                Err(error) => {
                    tracing::warn!(%error, id = offer.id, "could not start a plugin");
                    Vec::new()
                }
            }
        })
        .collect()
}
