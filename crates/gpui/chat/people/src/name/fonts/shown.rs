use gpui::SharedString;
use selixyyap_look::{NameFace, shown_in};

pub(crate) fn shown(face: NameFace, text: &SharedString) -> SharedString {
    match shown_in(text, Some(face.family)) {
        std::borrow::Cow::Borrowed(_) => text.clone(),
        std::borrow::Cow::Owned(changed) => changed.into(),
    }
}
