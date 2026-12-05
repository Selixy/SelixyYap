use selixyyap_core::chat::{Attachment, VIEW_HEIGHT, VIEW_WIDTH, fit};

pub const VIEW_SIDES: f32 = 160.0;
pub const VIEW_ENDS: f32 = 128.0;

pub fn natural_size(full: Option<(u32, u32)>, attachment: &Attachment) -> (u32, u32) {
    let (width, height) = full
        .or_else(|| {
            attachment
                .dimensions
                .map(|(width, height)| fit(width, height, VIEW_WIDTH, VIEW_HEIGHT))
        })
        .or_else(|| {
            attachment
                .preview
                .as_ref()
                .map(|preview| (preview.width, preview.height))
        })
        .unwrap_or((1, 1));
    (width.max(1), height.max(1))
}

pub fn fitted((width, height): (u32, u32), (across, down): (f32, f32)) -> (f32, f32) {
    let (width, height) = (width.max(1) as f32, height.max(1) as f32);
    let room = ((across - VIEW_SIDES).max(1.0), (down - VIEW_ENDS).max(1.0));
    let scale = 1f32.min(room.0 / width).min(room.1 / height);
    (
        (width * scale).round().max(1.0),
        (height * scale).round().max(1.0),
    )
}
