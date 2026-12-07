// Les pastilles des listes : rôle (couleur, nom, nombre des autres) et code d'invitation.

use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::chat::ServerRole;
use selixyyap_gpui_kit::{Glyph, Icon, metrics};
use selixyyap_server_settings::role_colour;

use crate::common::{Ui, line};

const CHIP: f32 = 24.0;
const DOT: f32 = 10.0;
const CODE_CHIP: f32 = 18.0;
const CODE_ICON: f32 = 12.0;

pub(crate) fn role_chip(ui: Ui<'_>, held: &[String], roles: &[ServerRole]) -> Option<AnyElement> {
    let mut known = roles.iter().filter(|role| held.contains(&role.id));
    let first = known.next()?;
    let more = known.count();
    let dot = div()
        .flex_none()
        .size(px(DOT))
        .rounded(px(DOT))
        .bg(gpui::rgb(role_colour(first.color.unwrap_or_default())));
    let chip = line()
        .w_auto()
        .min_w_0()
        .h(px(CHIP))
        .px(px(metrics::SPACE_XS))
        .gap(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_XS))
        .bg(ui.ink(|theme| theme.active))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .child(dot)
        .child(
            div()
                .min_w_0()
                .truncate()
                .child(SharedString::from(first.name.clone())),
        );
    let count = (more > 0).then(|| {
        div()
            .flex_none()
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ui.ink(|theme| theme.secondary))
            .child(format!("+{more}"))
    });
    Some(
        line()
            .w_auto()
            .min_w_0()
            .gap(px(metrics::SPACE_XXS))
            .child(chip)
            .children(count)
            .into_any_element(),
    )
}

pub(crate) fn code_chip(ui: Ui<'_>, code: &str) -> AnyElement {
    line()
        .w_auto()
        .min_w_0()
        .h(px(CODE_CHIP))
        .px(px(metrics::SPACE_XXS))
        .gap(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_XS))
        .bg(ui.ink(|theme| theme.active))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .child(Glyph::new(Icon::Link).size(CODE_ICON))
        .child(
            div()
                .min_w_0()
                .truncate()
                .child(SharedString::from(code.to_owned())),
        )
        .into_any_element()
}
