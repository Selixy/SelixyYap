use gpui::{
    AnyElement, Div, FontWeight, HighlightStyle, Hsla, IntoElement, ParentElement, Styled,
    StyledText, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{CHECKOUT_GEM, CHECKOUT_NITRO, Glyph, Icon, metrics, rgb_color};

use crate::common::{Ui, stack};

const NITRO: &str = "Nitro";

fn words(text: impl IntoElement) -> Div {
    div()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .child(text)
}

pub(super) fn steps(ui: Ui<'_>) -> Div {
    let faint = ui.ink(|theme| theme.secondary);
    let crumbs = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .child(words(tr("server_settings.checkout.select_plan")).font_weight(FontWeight::MEDIUM))
        .child(
            Glyph::new(Icon::ChevronRight)
                .size(metrics::ICON_SMALL)
                .color(faint),
        )
        .child(
            words(tr("server_settings.checkout.review"))
                .font_weight(FontWeight::MEDIUM)
                .text_color(faint),
        );
    stack().child(crumbs).child(
        words(tr("server_settings.checkout.intro"))
            .font_weight(FontWeight::MEDIUM)
            .text_color(faint),
    )
}

fn card((icon, size, ink): (Icon, f32, u32), text: impl IntoElement, fill: Hsla) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .px(px(metrics::SPACE_SM))
        .py(px(metrics::SPACE_XS))
        .min_h(px(metrics::BUTTON_SM + metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_SM))
        .bg(fill)
        .child(Glyph::new(icon).size(size).color(rgb_color(ink)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .child(text),
        )
}

pub(super) fn unused(ui: Ui<'_>, count: usize) -> Option<AnyElement> {
    (count > 0).then(|| {
        let key = match count {
            1 => "server_settings.checkout.unused_one",
            _ => "server_settings.checkout.unused_other",
        };
        let text = tr(key).replace("{count}", &count.to_string());
        card(
            (Icon::Boost, metrics::CHECKOUT_GLYPH, CHECKOUT_GEM),
            text,
            ui.ink(|theme| theme.chat),
        )
        .mt(px(metrics::SPACE_LG))
        .into_any_element()
    })
}

pub(super) fn discount(ui: Ui<'_>, nitro: bool) -> Option<AnyElement> {
    nitro.then(|| {
        let text = tr("server_settings.checkout.discount");
        let bold = text.find(NITRO).map(|at| {
            let weight = HighlightStyle::from(FontWeight::BOLD);
            (at..at + NITRO.len(), weight)
        });
        let text = StyledText::new(text).with_highlights(bold);
        card(
            (Icon::Nitro, metrics::ICON_MEDIUM, CHECKOUT_NITRO),
            text,
            ui.ink(|theme| theme.button_default),
        )
        .mb(px(metrics::SPACE_XS))
        .into_any_element()
    })
}
