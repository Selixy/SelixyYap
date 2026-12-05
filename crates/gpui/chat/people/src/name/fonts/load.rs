use std::{borrow::Cow, collections::HashMap};

use gpui::{App, Global};
use selixyyap_look::NameFace;

#[derive(Default)]
struct Loaded(HashMap<u8, bool>);

impl Global for Loaded {}

pub(crate) fn name_face(font: u8, cx: &mut App) -> Option<NameFace> {
    let face = selixyyap_look::name_face(font)?;
    if let Some(usable) = cx.default_global::<Loaded>().0.get(&font) {
        return usable.then_some(face);
    }
    let usable = cx
        .text_system()
        .add_fonts(vec![Cow::Borrowed(face.bytes)])
        .is_ok();
    cx.default_global::<Loaded>().0.insert(font, usable);
    usable.then_some(face)
}
