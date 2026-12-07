pub const FRAME_ROOM: f32 = 785.0;

pub fn room_for_frame(window_height: f32) -> bool {
    window_height > FRAME_ROOM
}

pub fn layer_height(across: f32, picture_width: u32, picture_height: u32) -> Option<f32> {
    (picture_width > 0)
        .then(|| (across * picture_height as f32 / picture_width as f32).round())
}
