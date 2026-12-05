use super::text::{file_uri, icon_png, xml_text};

#[test]
fn the_icon_has_a_png_picture() {
    let png = icon_png().unwrap();
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
}

#[test]
fn a_path_becomes_a_file_uri() {
    assert_eq!(
        file_uri(r"C:\Users\Zoë K\AppData\Local\0.png"),
        "file:///C:/Users/Zo%C3%AB%20K/AppData/Local/0.png"
    );
}

#[test]
fn toast_text_is_escaped() {
    assert_eq!(
        xml_text("<b>\"Tom & Jerry\"\u{1}\n"),
        "&lt;b&gt;&quot;Tom &amp; Jerry&quot;\n"
    );
}
