pub const FRAME_SIDE: f32 = 12.0;
pub const FRAME_SIDE_LARGE: f32 = 16.0;
pub const FRAME_TOP_SHIFT: f32 = 8.0;
pub const FRAME_ROOM: f32 = 785.0;

pub fn frame_side(large: bool) -> f32 {
    if large { FRAME_SIDE_LARGE } else { FRAME_SIDE }
}

pub fn frame_shift(large: bool) -> f32 {
    if large { FRAME_TOP_SHIFT } else { 0.0 }
}

pub fn room_for_frame(window_height: f32) -> bool {
    window_height > FRAME_ROOM
}

pub fn layer_height(across: f32, picture_width: u32, picture_height: u32) -> Option<f32> {
    (picture_width > 0)
        .then(|| (across * picture_height as f32 / picture_width as f32).round())
}
