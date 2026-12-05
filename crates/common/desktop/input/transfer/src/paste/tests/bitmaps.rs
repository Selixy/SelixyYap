use crate::paste::parse::bitmap;

fn v5_header(bits: u16, compression: u32, masks: [u32; 4], height: i32) -> Vec<u8> {
    let mut header = vec![0u8; 124];
    header[0..4].copy_from_slice(&124u32.to_le_bytes());
    header[4..8].copy_from_slice(&2i32.to_le_bytes());
    header[8..12].copy_from_slice(&height.to_le_bytes());
    header[12..14].copy_from_slice(&1u16.to_le_bytes());
    header[14..16].copy_from_slice(&bits.to_le_bytes());
    header[16..20].copy_from_slice(&compression.to_le_bytes());
    for (at, mask) in (40..).step_by(4).zip(masks) {
        header[at..at + 4].copy_from_slice(&mask.to_le_bytes());
    }
    header
}

const BGRA: [u8; 16] = [
    0, 0, 255, 128, 0, 255, 0, 255, 255, 0, 0, 255, 255, 255, 255, 0,
];
const RGBA: [u8; 16] = [
    0, 0, 255, 255, 255, 255, 255, 0, 255, 0, 0, 128, 0, 255, 0, 255,
];

#[test]
fn reads_alpha_from_a_32_bit_bitmap_without_masks() {
    let mut dib = v5_header(32, 0, [0, 0, 0, 0xff00_0000], 2);
    dib.extend(BGRA);
    assert_eq!(bitmap(&dib).unwrap().into_raw(), RGBA);
    dib.extend([0; 16]);
    assert_eq!(bitmap(&dib).unwrap().into_raw(), RGBA);

    let mut dib = v5_header(32, 0, [0; 4], -2);
    dib[0..4].copy_from_slice(&40u32.to_le_bytes());
    dib.truncate(40);
    dib.extend(BGRA[8..].iter().chain(&BGRA[..8]));
    assert_eq!(bitmap(&dib).unwrap().into_raw(), RGBA);
}

#[test]
fn reads_a_bitmap_with_masks_after_the_header() {
    let masks = [0xff_0000, 0xff00, 0xff, 0xff00_0000];
    let mut dib = v5_header(32, 3, masks, 2);
    dib.extend(masks[..3].iter().flat_map(|mask| mask.to_le_bytes()));
    dib.extend(BGRA);
    assert_eq!(bitmap(&dib).unwrap().into_raw(), RGBA);
}

#[test]
fn a_bitmap_without_alpha_is_opaque() {
    let mut opaque = BGRA;
    opaque
        .iter_mut()
        .skip(3)
        .step_by(4)
        .for_each(|alpha| *alpha = 0);
    let mut dib = v5_header(32, 0, [0; 4], 2);
    dib.extend(opaque);
    let pixels = bitmap(&dib).unwrap();
    assert!(pixels.pixels().all(|pixel| pixel[3] == 255));

    let mut dib = v5_header(24, 0, [0; 4], 1);
    dib.extend([0, 0, 255, 0, 255, 0, 0, 0]);
    assert_eq!(
        bitmap(&dib).unwrap().into_raw(),
        [255, 0, 0, 255, 0, 255, 0, 255]
    );
}

#[test]
fn refuses_a_short_bitmap() {
    let mut dib = v5_header(32, 0, [0; 4], 2);
    dib.extend(&BGRA[..12]);
    assert!(bitmap(&dib).is_none());
    assert!(bitmap(&dib[..20]).is_none());
}
