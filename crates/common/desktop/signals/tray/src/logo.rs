use selixyyap_desktop_window::{Rgba, rasterize};

pub(crate) fn logo(size: u32, unread: bool) -> Option<Rgba> {
    let mut svg = include_str!("../../../../assets/icons/logo.svg")
        .replacen(
            r#"width="24" height="24""#,
            &format!(r#"width="{size}" height="{size}""#),
            1,
        )
        .replacen(r##"fill="#fff" mask"##, r##"fill="#5865f2" mask"##, 1);
    if unread {
        svg = svg
            .replacen("</mask>", r#"<circle cx="74" cy="74" r="21" /></mask>"#, 1)
            .replacen(
                "</svg>",
                r##"<circle cx="74" cy="74" r="15" fill="#f0545e" /></svg>"##,
                1,
            );
    }
    rasterize(svg.as_bytes(), size)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_logo_is_blurple_and_unread_adds_a_red_dot() {
        let plain = super::logo(32, false).unwrap();
        let unread = super::logo(32, true).unwrap();
        assert_eq!((plain.width, plain.height), (32, 32));
        let blurple = |pixel: &[u8]| pixel == [0x58, 0x65, 0xf2, 255];
        let red = |pixel: &[u8]| pixel == [0xf0, 0x54, 0x5e, 255];
        assert!(plain.pixels.chunks_exact(4).any(blurple));
        assert!(!plain.pixels.chunks_exact(4).any(red));
        assert!(unread.pixels.chunks_exact(4).any(blurple));
        let corner = (24 * 32 + 24) * 4;
        assert!(red(&unread.pixels[corner..corner + 4]));
    }
}
