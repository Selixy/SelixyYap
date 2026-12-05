use selixyyap_core::{
    chat::ProfilePicture,
    i18n::{later, tr},
};

pub fn picture_words(kind: ProfilePicture, main: bool) -> (&'static str, &'static str) {
    let (change, reset) = match (kind, main) {
        (ProfilePicture::Avatar, true) => (
            later("common.change_avatar"),
            later("profile.menus.remove_avatar"),
        ),
        (ProfilePicture::Avatar, false) => (
            later("common.change_avatar"),
            later("profile.menus.reset_avatar"),
        ),
        (ProfilePicture::Banner, true) => (
            later("common.change_banner"),
            later("profile.menus.remove_banner"),
        ),
        (ProfilePicture::Banner, false) => (
            later("common.change_banner"),
            later("profile.menus.reset_banner"),
        ),
    };
    (tr(change), tr(reset))
}
