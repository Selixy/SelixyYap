use gpui::Hsla;
use selixyyap_gpui_kit::{Colour, color};

pub(crate) const MENTION_ALPHA: f32 = 0.08;
pub(crate) const MENTION_HOVER_ALPHA: f32 = 0.11;
pub(crate) const REPLY_ALPHA: f32 = 0.17;
pub(crate) const REPLY_HOVER_ALPHA: f32 = 0.21;
pub(crate) const EPHEMERAL_ALPHA: f32 = 0.05;
pub(crate) const EPHEMERAL_HOVER_ALPHA: f32 = 0.1;
pub const FILE_REVEAL: usize = usize::MAX / 2;
pub(crate) const TEXT_EXPANDED: usize = usize::MAX / 4;
pub(crate) const TEXT_MENU: usize = usize::MAX / 8;
pub(crate) const TEXT_NOWRAP: usize = usize::MAX / 16;
pub(crate) const TEXT_SOURCE: usize = usize::MAX / 32;
pub const BLOCKED_REVEAL: usize = usize::MAX;

pub(crate) fn tint(colour: Colour, alpha: f32) -> Hsla {
    color(colour).opacity(alpha)
}
