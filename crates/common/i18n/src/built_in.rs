use std::sync::OnceLock;

type Texts = &'static [(&'static str, &'static str)];

static TEXTS: OnceLock<Texts> = OnceLock::new();

pub fn set_built_in(texts: Texts) {
    let _ = TEXTS.set(texts);
}

pub(crate) fn built_in(code: &str) -> Option<&'static str> {
    TEXTS
        .get()?
        .iter()
        .find(|(built_in, _)| *built_in == code)
        .map(|(_, text)| *text)
}
