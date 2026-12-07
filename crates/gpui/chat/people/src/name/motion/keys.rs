use selixyyap_gpui_kit::cubic_bezier;

pub(super) fn keys(points: &[(f32, f32)], curve: [f32; 4], time: f32) -> f32 {
    let time = time.clamp(0.0, 1.0);
    for pair in points.windows(2) {
        let ((from_at, from), (to_at, to)) = (pair[0], pair[1]);
        if time <= to_at {
            let local = (time - from_at) / (to_at - from_at);
            return from + (to - from) * cubic_bezier(curve, local);
        }
    }
    points.last().map_or(0.0, |last| last.1)
}

#[cfg(test)]
mod tests {
    use super::keys;

    const LINEAR: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

    #[test]
    fn keys_hit_their_points() {
        let points = [(0.0, 1.0), (0.5, 3.0), (1.0, 3.0)];
        assert_eq!(keys(&points, LINEAR, 0.0), 1.0);
        assert!((keys(&points, LINEAR, 0.25) - 2.0).abs() < 0.01);
        assert_eq!(keys(&points, LINEAR, 2.0), 3.0);
    }

    #[test]
    fn eased_segment_stays_between_its_ends() {
        let points = [(0.0, 0.0), (1.0, 1.0)];
        let mid = keys(&points, [0.44, 0.29, 0.48, 1.0], 0.5);
        assert!(mid > 0.0 && mid < 1.0);
    }
}
