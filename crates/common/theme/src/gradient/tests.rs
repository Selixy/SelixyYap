use super::make::colour::hsl;
use super::{Campaign, VICE_CITY, listed, of, vice_city};
use crate::theme::Colour;
use selixyyap_discord::client_theme::{ClientTheme, CustomTheme};

#[test]
fn a_preset_is_discords() {
    let chroma = of(&ClientTheme::Preset(9)).unwrap();
    assert_eq!(chroma.stops.len(), 5);
    assert_eq!(chroma.stops[1].0, Colour::rgb(0x4c0ce0));
    assert!(chroma.dark);
    assert_eq!(chroma.overlays.chat, 0.8);
    assert!(of(&ClientTheme::Preset(999)).is_none());
}

#[test]
fn a_presets_base_is_its_darker_end_nearly_black() {
    let hexagon = of(&ClientTheme::Preset(23)).unwrap();
    let (hue, saturation, lightness) = hsl(hexagon.base);
    assert!((hue - 240.0).abs() < 2.0, "{hue}");
    assert!(saturation > 0.95 && (lightness - 0.05).abs() < 0.01);
    assert_eq!(hexagon.base_amount, 0.5);
}

#[test]
fn a_custom_gradient_spreads_colours_without_stops() {
    let custom = of(&ClientTheme::Custom(CustomTheme {
        colours: vec!["#9a53ff".into(), "nope".into(), "#140730".into()],
        stops: Vec::new(),
        angle: 90,
        base_mix: 70,
    }))
    .unwrap();
    assert_eq!(
        custom.stops,
        vec![(Colour::rgb(0x9a53ff), 0.0), (Colour::rgb(0x140730), 1.0)]
    );
    assert!(custom.overlays.chat > 0.48 && custom.overlays.chat < 0.8);
}

#[test]
fn discords_list_has_the_twenty_two_visible_gradients_in_order() {
    let ids: Vec<u32> = listed().map(|preset| preset.id).collect();
    assert_eq!(ids.len(), 22);
    assert_eq!(&ids[15..], [15, 17, 18, 20, 21, 19, 22]);
    assert!(!ids.contains(&16) && !ids.contains(&VICE_CITY));
    assert!(listed().all(|preset| !preset.name.is_empty()));
}

#[test]
fn vice_city_is_offered_for_its_season_only() {
    assert_eq!(vice_city(1_790_000_000, false), Campaign::Selectable);
    assert_eq!(vice_city(1_800_000_000, false), Campaign::Locked);
    assert_eq!(vice_city(1_800_000_000, true), Campaign::Selectable);
    assert_eq!(vice_city(1_803_146_400, true), Campaign::Hidden);
}
