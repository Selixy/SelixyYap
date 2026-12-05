fn bezier(first: f32, second: f32, at: f32) -> f32 {
    let rest = 1.0 - at;
    3.0 * rest * rest * at * first + 3.0 * rest * at * at * second + at * at * at
}

fn eased([x1, y1, x2, y2]: [f32; 4], time: f32) -> f32 {
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        if bezier(x1, x2, middle) < time {
            low = middle;
        } else {
            high = middle;
        }
    }
    bezier(y1, y2, (low + high) / 2.0)
}

pub(super) fn keys(points: &[(f32, f32)], curve: [f32; 4], time: f32) -> f32 {
    let time = time.clamp(0.0, 1.0);
    for pair in points.windows(2) {
        let ((from_at, from), (to_at, to)) = (pair[0], pair[1]);
        if time <= to_at {
            let local = (time - from_at) / (to_at - from_at);
            return from + (to - from) * eased(curve, local);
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
