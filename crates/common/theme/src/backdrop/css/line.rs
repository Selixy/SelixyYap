pub fn direction(angle: f32) -> (f32, f32) {
    let radians = angle.to_radians();
    (radians.sin(), -radians.cos())
}

pub fn length(angle: f32, width: f32, height: f32) -> f32 {
    let radians = angle.to_radians();
    (width * radians.sin()).abs() + (height * radians.cos()).abs()
}

pub fn fraction(angle: f32, window: (f32, f32), at: (f32, f32)) -> f32 {
    let (x, y) = direction(angle);
    let line = length(angle, window.0, window.1).max(f32::EPSILON);
    ((at.0 - window.0 / 2.0) * x + (at.1 - window.1 / 2.0) * y) / line + 0.5
}
