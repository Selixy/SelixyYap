use crate::text_preview::*;

#[test]
fn a_cut_head_drops_its_last_character_and_hidden_ones() {
    let cut = TextPreview::from_head("\u{feff}a\r\nbé".as_bytes(), 4, None);
    assert_eq!(cut.content, "a\nb");
}

#[test]
fn the_charset_of_the_content_type_decodes_the_head() {
    let latin = TextPreview::from_head(b"caf\xe9", 0, Some("text/plain; charset=iso-8859-1"));
    assert_eq!(latin.content, "café");
    let wide = TextPreview::from_head(b"o\0k\0", 0, Some("text/plain; charset=utf-16le"));
    assert_eq!(wide.content, "ok");
}
