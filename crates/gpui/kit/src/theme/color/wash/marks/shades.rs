use gpui::Hsla;

const VIEWER_SHADE_ALPHA: f32 = 0.5;

pub fn viewer_shade_color() -> Hsla {
    gpui::black().opacity(VIEWER_SHADE_ALPHA)
}
