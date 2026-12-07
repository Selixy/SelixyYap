use super::cubic_bezier;

const EASE: [f32; 4] = [0.42, 0.0, 1.0, 1.0];

pub fn ease_in_out_web(time: f32) -> f32 {
    if time < 0.5 {
        cubic_bezier(EASE, 2.0 * time) / 2.0
    } else {
        1.0 - cubic_bezier(EASE, 2.0 * (1.0 - time)) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::ease_in_out_web;

    #[test]
    fn the_web_curve_is_its_ease_mirrored_around_the_middle() {
        assert!((ease_in_out_web(0.25) - 0.1577).abs() < 0.001);
        assert!((ease_in_out_web(0.5) - 0.5).abs() < 0.001);
        assert!((ease_in_out_web(0.75) - 0.8423).abs() < 0.001);
    }
}
