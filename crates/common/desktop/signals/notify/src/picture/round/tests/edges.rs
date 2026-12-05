use crate::picture::round::cut::round;

#[test]
fn a_clear_pixels_hidden_colour_does_not_tint_the_picture() {
    let mut pixels = Vec::new();
    for _ in 0..16 {
        pixels.extend_from_slice(&[200, 30, 40, 255]);
        pixels.extend_from_slice(&[255, 255, 255, 0]);
    }
    let round = round(8, 4, &pixels).unwrap();
    for pixel in round.rgba.chunks(4) {
        if pixel[3] == 0 {
            assert_eq!(pixel, [0, 0, 0, 0]);
        } else {
            assert!(pixel[1] <= 31 && pixel[2] <= 41, "tinted {pixel:?}");
        }
    }
}

#[test]
fn missing_pixels_give_nothing() {
    assert!(round(0, 4, &[]).is_none());
    assert!(round(4, 4, &[0; 10]).is_none());
}
