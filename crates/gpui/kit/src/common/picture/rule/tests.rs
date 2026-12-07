use super::{Animations, Motion, Play, Stickers, play_of};

#[test]
fn pictures_play_without_the_pointer_by_default() {
    let settings = Animations::default();
    for motion in [Motion::Media, Motion::Emoji, Motion::Sticker, Motion::Card] {
        assert_eq!(play_of(motion, settings), Play::Free, "{motion:?}");
    }
}

#[test]
fn lists_and_sticker_choices_wait_for_the_pointer() {
    let settings = Animations::default();
    assert_eq!(play_of(Motion::Listed, settings), Play::Hover);
    assert_eq!(play_of(Motion::StickerChoice, settings), Play::Hover);
}

#[test]
fn reduced_motion_follows_discords_overrides() {
    let settings = Animations {
        reduced: true,
        lists: true,
        ..Animations::default()
    };
    assert_eq!(play_of(Motion::Media, settings), Play::Hover);
    assert_eq!(play_of(Motion::Emoji, settings), Play::Held);
    assert_eq!(play_of(Motion::Sticker, settings), Play::Hover);
    assert_eq!(play_of(Motion::Card, settings), Play::Hover);
    assert_eq!(play_of(Motion::Listed, settings), Play::Hover);
}

#[test]
fn each_accessibility_setting_stops_its_own_pictures() {
    let settings = Animations {
        gifs: false,
        emoji: false,
        stickers: Stickers::Never,
        ..Animations::default()
    };
    assert_eq!(play_of(Motion::Media, settings), Play::Hover);
    assert_eq!(play_of(Motion::Emoji, settings), Play::Held);
    assert_eq!(play_of(Motion::Sticker, settings), Play::Held);
    assert_eq!(play_of(Motion::StickerChoice, settings), Play::Held);
    assert_eq!(play_of(Motion::Card, settings), Play::Free);
}
