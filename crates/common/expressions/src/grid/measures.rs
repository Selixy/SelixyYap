pub const PICKER_WIDTH: f32 = 498.0;
pub const PICKER_HEIGHT: f32 = 486.0;
pub const REACTION_WIDTH: f32 = 408.0;
pub const REACTION_HEIGHT: f32 = 432.0;
pub const RAIL_WIDTH: f32 = 48.0;

pub fn columns(room: f32, step: f32) -> usize {
    ((room / step).floor() as usize).max(1)
}
