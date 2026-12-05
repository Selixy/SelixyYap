const FRAME_ART: f32 = 1312.0;
const STAPLE_TOP: f32 = 412.0;
const STAPLE_FOOT: f32 = 212.0;

pub fn staple_top(across: f32, shift: f32, height: f32) -> f32 {
    across * STAPLE_TOP / FRAME_ART + shift - height
}

pub fn staple_foot(across: f32) -> f32 {
    across * STAPLE_FOOT / FRAME_ART
}
