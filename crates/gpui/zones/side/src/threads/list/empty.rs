// L'état vide du panneau des fils : dessin, titre, explication et, quand on peut en créer,
// le bouton « Créer un fil ».

use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Button, ButtonSize, Glyph, Icon, color, metrics, theme};

const ILLUSTRATION: f32 = 144.0;
const GLYPH: f32 = 40.0;

pub(super) fn empty(create: Option<Button>, cx: &App) -> AnyElement {
    let ink = color(theme(cx).text);
    let title = div()
        .mb(px(metrics::SPACE_XS))
        .text_size(px(metrics::DISPLAY_TEXT_SIZE))
        .line_height(px(metrics::DISPLAY_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .child(tr("header_popovers.there_are_no_threads"));
    let words = div()
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .child(tr("header_popovers.stay_focused_on_a_conversation_with_a_th"));
    let call = create.map(|button| {
        div()
            .mt(px(metrics::SPACE_LG))
            .child(button.size(ButtonSize::Md))
    });
    div()
        .flex()
        .flex_col()
        .items_center()
        .w_full()
        .py(px(2.0 * metrics::SPACE_MD))
        .px(px(3.0 * metrics::SPACE_MD))
        .text_center()
        .text_color(ink)
        .text_size(px(metrics::TEXT_SIZE))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(ILLUSTRATION))
                .mb(px(metrics::SPACE_SM))
                .child(
                    Glyph::new(Icon::Thread)
                        .size(GLYPH)
                        .color(color(theme(cx).muted)),
                ),
        )
        .child(title)
        .child(words)
        .children(call)
        .into_any_element()
}
