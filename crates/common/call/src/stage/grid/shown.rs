use super::Rect;

pub fn shown_at(bounds: Rect, scrolled: f32, height: f32, scale: f32) -> Option<(u32, u32)> {
    let pixels = |side: f32| ((side * scale).round() as u32).max(2);
    let top = bounds.y - scrolled;
    (bounds.width > 0.0 && top < height && top + bounds.height > 0.0)
        .then(|| (pixels(bounds.width), pixels(bounds.height)))
}
