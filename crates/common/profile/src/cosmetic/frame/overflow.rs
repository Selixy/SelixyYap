use selixyyap_core::chat::ProfileFrame;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameOverflow {
    pub top: f32,
    pub side: f32,
    pub bottom: f32,
}

pub fn frame_overflow(frame: &ProfileFrame, width: f32) -> FrameOverflow {
    let scale = width / frame.inner_width.max(1) as f32;
    FrameOverflow {
        top: frame.overflow_top as f32 * scale,
        side: frame.overflow_horizontal as f32 * scale,
        bottom: frame.overflow_bottom as f32 * scale,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overflow_follows_the_frame_and_the_card_width() {
        let frame = ProfileFrame {
            inner_width: 1200,
            overflow_top: 304,
            overflow_bottom: 212,
            overflow_horizontal: 56,
            ..Default::default()
        };
        let overflow = frame_overflow(&frame, 300.);
        assert_eq!(
            overflow,
            FrameOverflow {
                top: 76.,
                side: 14.,
                bottom: 53.,
            }
        );
    }
}
