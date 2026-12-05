use super::{alpha, red};
use crate::picture::round::cut::{MAX_SIDE, round};

#[test]
fn the_corners_are_clear_and_the_middle_keeps_the_picture() {
    let round = round(128, 128, &red(128, 128)).unwrap();
    assert_eq!(round.side, 128);
    for (x, y) in [(0, 0), (127, 0), (0, 127), (127, 127), (3, 3)] {
        assert_eq!(alpha(&round, x, y), 0, "corner {x},{y}");
    }
    assert_eq!(alpha(&round, 64, 64), 255);
    assert_eq!(&round.rgba[(64 * 128 + 64) * 4..][..4], &[200, 30, 40, 255]);
    for (x, y) in [(64, 1), (1, 64), (126, 64), (64, 126)] {
        assert_eq!(alpha(&round, x, y), 255, "side {x},{y}");
    }
}

#[test]
fn the_edge_is_smooth() {
    let round = round(128, 128, &red(128, 128)).unwrap();
    let partial = (0..128)
        .map(|d| alpha(&round, d, d))
        .filter(|alpha| (1..255).contains(alpha))
        .count();
    assert!(partial >= 1, "no antialiased pixel on the diagonal");
    let diameter = (0..128).filter(|x| alpha(&round, *x, 64) == 255).count();
    assert!((126..=128).contains(&diameter));
}

#[test]
fn a_big_or_wide_picture_becomes_a_square_of_at_most_the_largest_side() {
    let big = round(1024, 600, &red(1024, 600)).unwrap();
    assert_eq!(big.side, 256);
    assert_eq!(big.rgba.len(), 256 * 256 * 4);
    assert_eq!(MAX_SIDE, 256);
    let small = round(48, 64, &red(48, 64)).unwrap();
    assert_eq!(small.side, 48);
}
