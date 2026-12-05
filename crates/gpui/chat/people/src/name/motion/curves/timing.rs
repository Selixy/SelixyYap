use std::time::Duration;

use gpui::Animation;

const NEON: u8 = 3;
const TOON: u8 = 4;
const POP: u8 = 5;
const PRISM: u8 = 7;
const GUMMY: u8 = 8;
const SLOW: Duration = Duration::from_secs(4);
const PRISM_CYCLE: Duration = Duration::from_secs(2);
pub(super) const FLICKER_CURVE: [f32; 4] = [0.24, 0.31, 0.36, 0.93];
pub(super) const SWAY_CURVE: [f32; 4] = [0.44, 0.29, 0.48, 1.0];

pub(crate) fn animation(effect: u8, looped: bool) -> Option<Animation> {
    let duration = match effect {
        NEON | TOON | POP | GUMMY => SLOW,
        PRISM => PRISM_CYCLE,
        _ => return None,
    };
    let animation = Animation::new(duration);
    Some(if looped {
        animation.repeat()
    } else {
        animation
    })
}
