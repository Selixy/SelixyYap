use super::{
    ACTIVE_WASH, BLACK, BORDER_WASH, CONTROL_HOVER_WASH, CONTROL_WASH, HOVER_WASH, ROW_HOVER_WASH,
    Rgba, WASH, input_opacity, oklab_mix, solid, wash,
};
use crate::{
    gradient::Gradient,
    theme::{Colour, Theme},
};

fn mixed(colour: Colour, other: Colour, amount: f32) -> Colour {
    oklab_mix(colour.into(), other.into(), amount).into()
}

fn control(alpha: f32) -> Colour {
    Rgba { a: alpha, ..WASH }.into()
}

pub fn neutral(mut theme: Theme, gradient: &Gradient) -> Theme {
    for surface in [
        &mut theme.rail,
        &mut theme.sidebar,
        &mut theme.panel,
        &mut theme.chat,
        &mut theme.stage,
        &mut theme.field,
        &mut theme.raised,
        &mut theme.surface_highest,
        &mut theme.tooltip,
        &mut theme.scrollbar_thin,
        &mut theme.scrollbar_auto,
    ] {
        *surface = mixed(*surface, gradient.base, gradient.base_amount);
    }
    for border in [&mut theme.line, &mut theme.edge] {
        *border = mixed(*border, gradient.base, gradient.border_amount);
    }
    for ink in [
        &mut theme.text,
        &mut theme.secondary,
        &mut theme.muted,
        &mut theme.faint,
    ] {
        *ink = mixed(*ink, gradient.text, gradient.text_amount);
    }
    let base: Rgba = gradient.base.into();
    theme.button_default = control(CONTROL_WASH);
    theme.button_default_hover = control(CONTROL_HOVER_WASH);
    theme.sunken = wash(BLACK, input_opacity(theme.dark), base, gradient.base_amount).into();
    let border: Colour = wash(WASH, BORDER_WASH, base, gradient.border_amount).into();
    theme.outline = border;
    theme.outline_chat = border;
    theme.outline_field = border;
    theme.border_normal = border;
    theme.row_hover = wash(WASH, ROW_HOVER_WASH, base, gradient.base_amount).into();
    theme.hover = wash(WASH, HOVER_WASH, base, gradient.base_amount).into();
    theme.active = wash(WASH, ACTIVE_WASH, base, gradient.base_amount).into();
    theme
}

pub fn over(theme: Theme, gradient: &Gradient) -> Theme {
    let mut theme = neutral(theme, gradient);
    let overlay: Rgba = gradient.overlay.into();
    let stops: Vec<Rgba> = gradient.stops.iter().map(|stop| stop.0.into()).collect();
    let level = |opacity: f32| -> Colour { solid(&stops, overlay, opacity).into() };
    theme.rail = level(gradient.overlays.higher);
    theme.sidebar = level(gradient.overlays.high);
    theme.chat = level(gradient.overlays.chat);
    theme.stage = theme.chat;
    theme.panel = level(gradient.overlays.highest);
    theme.field = theme.panel;
    theme
}

#[cfg(all(test, feature = "discord"))]
mod tests {
    use selixyyap_discord::client_theme::ClientTheme;

    use super::*;
    use crate::{gradient, theme::DEFAULT};

    #[test]
    fn each_level_lays_the_overlay_over_the_middle_of_the_gradient() {
        let gradient = gradient::of(&ClientTheme::Preset(0)).unwrap();
        let shown = over(DEFAULT.theme, &gradient);
        assert!(shown.rail.rgb_part() < shown.sidebar.rgb_part());
        assert_eq!(shown.chat, shown.stage);
        assert_eq!(shown.panel.alpha(), 255);
        assert_ne!(shown.text, DEFAULT.theme.text);
    }
}
