use gpui::{App, Hsla};
use selixyyap_theme::backdrop::{Rgba, wash};
use selixyyap_theme::{gradient::Gradient, theme::Colour};

use crate::{Theme, backdrop_gradient, color, theme};

const GROUND_ALPHA: f32 = 0.2392;
const GRADIENT_INK: u32 = 0xa9bbff;

#[derive(Clone, Copy)]
pub struct MentionColors {
    pub ground: Hsla,
    pub ink: Hsla,
}

pub fn mention_colors(cx: &App) -> MentionColors {
    mixed_mention(&theme(cx), backdrop_gradient(cx))
}

fn mixed_mention(theme: &Theme, gradient: Option<&Gradient>) -> MentionColors {
    let Some(gradient) = gradient.filter(|_| theme.dark) else {
        return MentionColors {
            ground: color(theme.accent).opacity(GROUND_ALPHA),
            ink: color(theme.mention()),
        };
    };
    let ground = wash(
        theme.accent.into(),
        GROUND_ALPHA,
        gradient.base.into(),
        gradient.base_amount,
    );
    let ink: Rgba = wash(
        Colour::rgb(GRADIENT_INK).into(),
        1.0,
        gradient.text.into(),
        gradient.text_amount,
    );
    MentionColors {
        ground: color(ground.into()),
        ink: color(ink.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::mixed_mention;
    use crate::standard_dark;

    #[test]
    fn without_a_gradient_the_ground_is_the_accent_not_the_ink() {
        let theme = standard_dark();
        let shown = mixed_mention(&theme, None);
        assert!(shown.ground == crate::color(theme.accent).opacity(super::GROUND_ALPHA));
    }
}
