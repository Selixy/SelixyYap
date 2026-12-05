use selixyyap_model::chat::Presence;

use super::{DotInk, dot_color, dot_frame, dot_metrics, dot_shape};

#[test]
fn each_avatar_size_takes_the_largest_discord_size_not_above_it() {
    assert_eq!(dot_metrics(40), (12, 4, 0));
    assert_eq!(dot_metrics(10), (6, 2, 0));
    assert_eq!(dot_metrics(80), (16, 6, 4));
}

#[test]
fn a_phone_stands_taller_than_a_dot() {
    let dot = dot_frame(32.0, Some(Presence::Online));
    let phone = dot_frame(32.0, Some(Presence::Mobile));
    assert_eq!((dot.width, dot.height), (16.0, 16.0));
    assert_eq!((phone.width, phone.height), (16.0, 21.0));
    assert_eq!(phone.top + phone.height, dot.top + dot.height);
}

#[test]
fn every_shape_starts_with_its_ring() {
    for presence in [
        Presence::Online,
        Presence::Mobile,
        Presence::Idle,
        Presence::DoNotDisturb,
        Presence::Offline,
    ] {
        assert_eq!(dot_shape(presence, 32)[0].ink, DotInk::Ground);
    }
}

#[test]
fn each_ink_takes_the_web_color_of_its_theme() {
    assert_eq!(dot_color(DotInk::Live, true), Some(0x45a366));
    assert_eq!(dot_color(DotInk::Idle, true), Some(0xffc04e));
    assert_eq!(dot_color(DotInk::Busy, true), Some(0xda3e44));
    assert_eq!(dot_color(DotInk::Faint, false), Some(0x5f606a));
    assert_eq!(dot_color(DotInk::Ground, true), None);
}
