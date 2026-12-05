use crate::standard_theme::STANDARD;
use crate::theme::{BUILT_IN, Custom, DEFAULT, Theme, find};

pub fn lookup<'a>(id: &str, custom: &'a [Custom]) -> Option<(&'a str, Theme)> {
    find(id)
        .map(|built_in| (built_in.id, built_in.theme))
        .or_else(|| {
            custom
                .iter()
                .find(|custom| custom.id == id)
                .map(|custom| (custom.id.as_str(), custom.theme))
        })
}

pub fn chosen<'a>(id: Option<&str>, custom: &'a [Custom]) -> (&'a str, Theme) {
    id.and_then(|id| lookup(id, custom))
        .unwrap_or((DEFAULT.id, DEFAULT.theme))
}

pub struct Start<'a> {
    pub id: &'a str,
    pub base: &'static str,
    pub name: &'a str,
    pub theme: Theme,
}

pub fn starts(custom: &[Custom]) -> impl Iterator<Item = Start<'_>> {
    STANDARD
        .iter()
        .chain(&BUILT_IN)
        .map(|built_in| Start {
            id: built_in.id,
            base: built_in.id,
            name: built_in.name,
            theme: built_in.theme,
        })
        .chain(custom.iter().map(|custom| Start {
            id: &custom.id,
            base: custom.base,
            name: &custom.name,
            theme: custom.theme,
        }))
}
