use selixyyap_core::{
    chat::Activities,
    discord::status_parts,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusLine {
    pub words: String,
    pub emoji: Option<String>,
}

pub fn status_of(line: &str, activities: &Activities) -> StatusLine {
    if activities
        .iter()
        .any(|activity| activity.line().as_deref() == Some(line))
    {
        return StatusLine::default();
    }
    let (emoji, words) = status_parts(line);
    StatusLine {
        words: words.to_owned(),
        emoji,
    }
}
