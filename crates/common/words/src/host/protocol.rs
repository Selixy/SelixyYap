use std::{
    ops::Range,
    path::{Component, Path, PathBuf},
};

use serde_json::{Map, Value, json};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Completion {
    pub range: Range<usize>,
    pub words: Vec<String>,
}

pub trait Words: Send {
    fn suggest(
        &mut self,
        text: &str,
        caret: usize,
        languages: &[String],
        forced: Option<&str>,
    ) -> Option<Completion>;

    fn learn(&mut self, text: &str);
}

pub(super) fn suggest_fields(
    text: &str,
    caret: usize,
    languages: &[String],
    forced: Option<&str>,
) -> Map<String, Value> {
    Map::from_iter([
        ("text".to_owned(), json!(text)),
        ("cursor".to_owned(), json!(caret)),
        ("languages".to_owned(), json!(languages)),
        ("language".to_owned(), json!(forced)),
    ])
}

pub(super) fn learn_fields(text: &str) -> Map<String, Value> {
    Map::from_iter([("text".to_owned(), json!(text))])
}

pub(super) fn completion(answer: &Value) -> Option<Completion> {
    if answer.get("ok")? != true {
        return None;
    }
    let range = answer.get("range")?.as_array()?;
    let words: Vec<String> = answer
        .get("words")?
        .as_array()?
        .iter()
        .filter_map(|word| word.as_str().map(str::to_owned))
        .collect();
    let start = usize::try_from(range.first()?.as_u64()?).ok()?;
    let end = usize::try_from(range.get(1)?.as_u64()?).ok()?;
    (!words.is_empty()).then_some(Completion {
        range: start..end,
        words,
    })
}

const MOST_EMOJIS: usize = 5000;
const LONGEST_CODE: usize = 64;

pub(super) fn emoji_list(answer: &Value, data: &Path) -> Vec<(String, PathBuf)> {
    let listed = answer.get("emojis").and_then(Value::as_array);
    listed
        .into_iter()
        .flatten()
        .filter_map(|emoji| {
            let code = emoji.get("code")?.as_str()?;
            let file = Path::new(emoji.get("file")?.as_str()?);
            let inside = file
                .components()
                .all(|part| matches!(part, Component::Normal(_)));
            let sized = (2..=LONGEST_CODE).contains(&code.len());
            (inside && sized).then(|| (code.to_owned(), data.join(file)))
        })
        .take(MOST_EMOJIS)
        .collect()
}
