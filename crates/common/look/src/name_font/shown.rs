// Un pseudo tel qu'il se donne au moteur de texte dans sa police.

use std::borrow::Cow;

use super::table::SPACELESS;

const NO_BREAK_SPACE: &str = "\u{a0}";

pub fn shown_in<'a>(name: &'a str, family: Option<&str>) -> Cow<'a, str> {
    if family == Some(SPACELESS) && name.contains(' ') {
        name.replace(' ', NO_BREAK_SPACE).into()
    } else {
        name.into()
    }
}
