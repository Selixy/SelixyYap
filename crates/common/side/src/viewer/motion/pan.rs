pub const ZOOMED_SCALE: f32 = 2.5;
const CLICK_SLACK: f32 = 20.0;

fn axis(size: f32, view: f32, offset: f32, delta: f32) -> f32 {
    if size <= view {
        return offset;
    }
    let reach = (size - view) / 2.0;
    (offset + delta).clamp(-reach, reach)
}

pub fn panned(
    size: (f32, f32),
    view: (f32, f32),
    offset: (f32, f32),
    delta: (f32, f32),
) -> (f32, f32) {
    (
        axis(size.0, view.0, offset.0, delta.0),
        axis(size.1, view.1, offset.1, delta.1),
    )
}

pub fn zoomed_at(cursor: (f32, f32), fitted: (f32, f32), view: (f32, f32)) -> (f32, f32) {
    let size = (fitted.0 * ZOOMED_SCALE, fitted.1 * ZOOMED_SCALE);
    let delta = (
        -(cursor.0 - view.0 / 2.0) * (ZOOMED_SCALE - 1.0),
        -(cursor.1 - view.1 / 2.0) * (ZOOMED_SCALE - 1.0),
    );
    panned(size, view, (0.0, 0.0), delta)
}

pub fn is_click(down: (f32, f32), up: (f32, f32)) -> bool {
    (up.0 - down.0).hypot(up.1 - down.1) < CLICK_SLACK
}
