use gpui::{
    AnyElement, App, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use selixyyap_gpui_kit::{Glyph, Icon, Popout, metrics};
use selixyyap_server_settings::role_colour;

use super::swatches::swatch;
use crate::common::{Ui, entry};
use crate::pages::server::people::roles::{Edit, HEX};

fn pen() -> AnyElement {
    div()
        .absolute()
        .top(px(metrics::ROLE_SWATCH_PEN_INSET))
        .right(px(metrics::ROLE_SWATCH_PEN_INSET))
        .child(
            Glyph::new(Icon::Pencil)
                .size(metrics::ROLE_SWATCH_PEN)
                .color(gpui::white()),
        )
        .into_any_element()
}

fn hex_popout(ui: Ui<'_>, edit: &Edit<'_>) -> Option<AnyElement> {
    let at = ui.screen.local.colour_at?;
    let screen = ui.handle.screen();
    let dismiss = move |_: &mut Window, cx: &mut App| {
        screen
            .update(cx, |screen, cx| {
                screen.local.colour_at = None;
                cx.notify();
            })
            .ok();
    };
    let shown = format!("#{:06x}", role_colour(edit.draft.color));
    let field = entry(ui, (HEX, &edit.draft.id), &shown, edit.editable);
    Some(
        Popout::new("role-colour-hex", at)
            .on_dismiss(dismiss)
            .child(
                div()
                    .w(px(metrics::ROLE_SWATCH_WIDE * 2.0))
                    .child(field),
            )
            .into_any_element(),
    )
}

pub(super) fn custom_swatch(ui: Ui<'_>, edit: &Edit<'_>, chosen: bool) -> AnyElement {
    let colour = role_colour(edit.draft.color);
    let size = (
        metrics::ROLE_SWATCH_WIDE,
        metrics::ROLE_SWATCH_TALL,
        metrics::ICON_MEDIUM,
    );
    let swatch = swatch("role-colour-custom", colour, size, chosen)
        .relative()
        .border_1()
        .border_color(gpui::white().opacity(metrics::ROLE_SWATCH_EDGE_ALPHA))
        .child(pen());
    let swatch = if chosen {
        swatch
    } else {
        swatch.bg(gpui::transparent_black())
    };
    let open = ui.handle.act(|screen, event, _| {
        screen.local.colour_at = Some(event.position());
    });
    let swatch = if edit.editable {
        swatch
            .cursor_pointer()
            .on_click(open)
            .into_any_element()
    } else {
        swatch.into_any_element()
    };
    div()
        .child(swatch)
        .children(hex_popout(ui, edit))
        .into_any_element()
}
