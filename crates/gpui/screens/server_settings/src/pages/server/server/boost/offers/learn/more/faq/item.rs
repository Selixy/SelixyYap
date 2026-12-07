use gpui::{
    AnyElement, Div, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::{i18n::tr, links::SERVER_BOOST_HELP};
use selixyyap_gpui_kit::{
    BOOST_FAQ_CLOSED, BOOST_FAQ_INK, BOOST_FAQ_OPEN, BOOST_PAGE_SECONDARY, Glyph, Icon, metrics,
    rgb_color,
};

use super::entries::HELP_PHRASE_KEY;
use crate::common::{Ui, stack, web_linked};

fn question(key: &'static str, open: bool) -> Div {
    let chevron = if open {
        Icon::ChevronUp
    } else {
        Icon::ChevronDown
    };
    div()
        .flex()
        .items_center()
        .justify_between()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .child(tr(key))
        .child(
            Glyph::new(chevron)
                .size(metrics::BOOST_FAQ_CHEVRON)
                .color(rgb_color(BOOST_PAGE_SECONDARY)),
        )
}

fn answer(ui: Ui<'_>, key: &'static str) -> Div {
    let words = tr(key);
    let phrase = tr(HELP_PHRASE_KEY);
    div()
        .pt(px(metrics::SPACE_XXS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb_color(BOOST_PAGE_SECONDARY))
        .child(web_linked(
            ui,
            "boost-faq-help",
            (words.into(), phrase),
            SERVER_BOOST_HELP,
        ))
}

pub(super) fn item(
    ui: Ui<'_>,
    index: usize,
    (title, body): (&'static str, &'static str),
) -> AnyElement {
    let open = ui.screen.local.learn_question == Some(index);
    let [ground, edge] = if open {
        BOOST_FAQ_OPEN
    } else {
        BOOST_FAQ_CLOSED
    };
    let ink = if open {
        BOOST_FAQ_INK
    } else {
        BOOST_PAGE_SECONDARY
    };
    let press = ui.handle.act(move |screen, _, cx| {
        screen.local.learn_question = (!open).then_some(index);
        cx.notify();
    });
    stack()
        .id(("boost-faq", index))
        .cursor_pointer()
        .p(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_color(rgb_color(edge))
        .bg(rgb_color(ground))
        .text_color(rgb_color(ink))
        .hover(|style| style.text_color(rgb_color(BOOST_FAQ_INK)))
        .on_click(press)
        .child(question(title, open))
        .children(open.then(|| answer(ui, body)))
        .into_any_element()
}
