use std::path::Path;

use selixyyap_layout::{Layout, Placement, store};

pub const DEFAULT_WINDOW: (u32, u32) = (1120, 760);
pub const MIN_WINDOW: (f32, f32) = (800.0, 560.0);
pub const MOST_WINDOW: f32 = 16384.0;

pub fn kept_size(kept: Placement, zoom: f32) -> (f32, f32) {
    let width = kept.width as f32 / zoom;
    let height = kept.height as f32 / zoom;
    (
        width.clamp(MIN_WINDOW.0, MOST_WINDOW),
        height.clamp(MIN_WINDOW.1, MOST_WINDOW),
    )
}

pub fn keep_placement(
    layout: &mut Layout,
    root: &Path,
    (width, height): (f32, f32),
    position: Option<[i32; 2]>,
    maximized: bool,
) {
    let now = match layout.placement {
        Some(before) if maximized => Placement {
            maximized,
            ..before
        },
        _ => Placement {
            width: width.round() as u32,
            height: height.round() as u32,
            position,
            maximized,
        },
    };
    if layout.placement != Some(now) {
        layout.placement = Some(now);
        store(root, "placement", now);
    }
}
