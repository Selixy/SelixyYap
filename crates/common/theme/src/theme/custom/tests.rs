use crate::theme::{BONFIRE, Colour, Custom, DEFAULT, chosen, find, hex, parse};

#[test]
fn colours_read_and_write_as_hex() {
    assert_eq!(parse("#ffbf47"), Some(Colour::rgb(0xffbf47)));
    assert_eq!(parse("#fff"), Some(Colour::rgb(0xffffff)));
    assert_eq!(parse("#ffbf4726").map(Colour::alpha), Some(0x26));
    assert_eq!(parse("ffbf47"), None);
    assert_eq!(hex(Colour::rgba(0xffffff10)), "#ffffff10");
    assert_eq!(hex(BONFIRE.accent), "#5865f2");
}

#[test]
fn a_custom_theme_takes_its_bases_colour_for_any_it_lacks() {
    let stored = r##"{"id": "custom:1", "name": "Plum", "base": "nord",
        "colours": {"chat": "#2a1a3a", "nonsense": "#000", "rail": "blue"}}"##;
    let custom: Custom = serde_json::from_str(stored).unwrap();
    let nord = find("nord").unwrap().theme;
    assert_eq!(custom.base, "nord");
    assert_eq!(custom.theme.chat, Colour::rgb(0x2a1a3a));
    assert_eq!(custom.theme.rail, nord.rail, "not a colour");
    assert_eq!(custom.theme.dark, nord.dark);
    assert_eq!(
        chosen(Some("custom:1"), std::slice::from_ref(&custom)).1,
        custom.theme
    );
    assert_eq!(chosen(Some("gone"), &[custom]).0, DEFAULT.id);
    assert_eq!(chosen(None, &[]), (DEFAULT.id, DEFAULT.theme));
}
