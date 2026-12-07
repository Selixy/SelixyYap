fn along(first: f32, second: f32, at: f32) -> f32 {
    let rest = 1.0 - at;
    3.0 * rest * rest * at * first + 3.0 * rest * at * at * second + at * at * at
}

pub fn cubic_bezier([x1, y1, x2, y2]: [f32; 4], time: f32) -> f32 {
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        if along(x1, x2, middle) < time {
            low = middle;
        } else {
            high = middle;
        }
    }
    along(y1, y2, (low + high) / 2.0)
}
