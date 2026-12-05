use gpui::Hsla;
use selixyyap_gpui_kit::{Colour, color};

pub(crate) const MENTION_ALPHA: f32 = 0.08;
pub(crate) const MENTION_HOVER_ALPHA: f32 = 0.11;
pub(crate) const REPLY_ALPHA: f32 = 0.17;
pub(crate) const REPLY_HOVER_ALPHA: f32 = 0.21;
pub(crate) const EPHEMERAL_ALPHA: f32 = 0.05;
pub(crate) const EPHEMERAL_HOVER_ALPHA: f32 = 0.1;
pub const FILE_REVEAL: usize = usize::MAX / 2;
pub const BLOCKED_REVEAL: usize = usize::MAX;

pub(crate) fn tint(colour: Colour, alpha: f32) -> Hsla {
    color(colour).opacity(alpha)
}
