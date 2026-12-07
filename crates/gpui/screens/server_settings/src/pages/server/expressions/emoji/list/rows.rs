use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Application, EmojiPage, ExpressionRules, ServerSettings, SettingsPage},
    i18n::tr,
};
use selixyyap_gpui_kit::{HuggingList, border_subtle, color, metrics, wash_color};
use selixyyap_gpui_session::Session;

use super::{
    counts::{Counts, Slot},
    row::emoji_row,
};
use crate::{
    common::{Handle, Ui, line, note, section_title},
    pages::server::expressions::shared::slots,
};

pub(super) const ROW: f32 = 77.0;
pub(super) const IMAGE_COLUMN: f32 = 49.0;
pub(super) const NAME_COLUMN: f32 = 257.0;
const HEAD: f32 = 36.0;

fn heading_row(ui: Ui<'_>, page: &EmojiPage, animated: bool) -> AnyElement {
    let title = if animated {
        tr("server_settings.expressions.animated_emoji")
    } else {
        tr("common.emoji")
    };
    let none = (page.count(animated) == 0).then(|| {
        div()
            .flex()
            .justify_center()
            .pt(px(metrics::SPACE_SM))
            .text_size(px(metrics::TITLE_TEXT_SIZE))
            .line_height(px(metrics::TITLE_LINE_HEIGHT))
            .font_weight(FontWeight::BOLD)
            .text_color(ui.ink(|theme| theme.muted))
            .child(tr("server_settings.expressions.none"))
    });
    let after_none = animated && page.count(false) == 0;
    let top = if after_none { 0.0 } else { metrics::SPACE_MD };
    let bottom = if none.is_some() {
        0.0
    } else {
        metrics::SPACE_MD
    };
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XXS))
        .w(px(metrics::LAYER_CONTENT_WIDTH))
        .pt(px(top))
        .pb(px(bottom))
        .child(section_title(ui, title))
        .child(note(ui, slots(page.free(animated))).text_color(ui.ink(|theme| theme.text)))
        .children(none)
        .into_any_element()
}

fn table_head(ui: Ui<'_>) -> AnyElement {
    let cell = |words: &'static str| {
        note(ui, tr(words))
            .font_weight(FontWeight::BOLD)
            .text_color(ui.ink(|theme| theme.text))
    };
    line()
        .w(px(metrics::LAYER_CONTENT_WIDTH))
        .h(px(HEAD))
        .gap(px(0.0))
        .px(px(metrics::SPACE_MD))
        .rounded_t(px(metrics::TABLE_RADIUS))
        .border(px(metrics::BORDER))
        .border_color(color(border_subtle(ui.cx)))
        .bg(wash_color(metrics::CARD_GROUND_WASH))
        .child(
            div()
                .w(px(IMAGE_COLUMN))
                .child(cell("server_settings.expressions.image")),
        )
        .child(div().w(px(NAME_COLUMN)).child(cell("common.name")))
        .child(
            div()
                .flex_1()
                .child(cell("server_settings.expressions.uploaded_by")),
        )
        .into_any_element()
}

fn current(app: &Application) -> Option<(&ServerSettings, &EmojiPage)> {
    let core = app.state.server_settings.as_ref()?;
    match core.page.as_ref()? {
        SettingsPage::Emoji(page) => Some((core, page)),
        _ => None,
    }
}

fn slot(
    ui: Ui<'_>,
    page: &EmojiPage,
    rules: &ExpressionRules<'_>,
    (counts, index): (Counts, usize),
) -> Option<AnyElement> {
    match counts.at(index) {
        Slot::Heading(animated) => Some(heading_row(ui, page, animated)),
        Slot::Columns => Some(table_head(ui)),
        Slot::Emoji(animated, nth) => {
            let listed = page
                .emojis
                .iter()
                .rev()
                .filter(|emoji| emoji.animated == animated)
                .nth(nth)?;
            let last = nth + 1 == page.count(animated);
            Some(emoji_row(ui, listed, rules, (index, last)))
        }
    }
}

pub(crate) fn emoji_list(ui: Ui<'_>, page: &EmojiPage) -> AnyElement {
    let counts = Counts::of(page);
    let session = ui.handle.session().clone();
    let screen = ui.handle.screen();
    let chat = ui.chat.clone();
    HuggingList::new("emoji-list", counts.len(), move |index, window, cx| {
        let empty = || div().into_any_element();
        Session::sync_later(&session, window);
        let Some(entity) = screen.upgrade() else {
            return empty();
        };
        let handle = Handle::new(session.clone(), screen.clone());
        let app = session.read(cx).app();
        let Some((core, page)) = current(app) else {
            return empty();
        };
        let ui = Ui::new(entity.read(cx), app, &chat, &handle, cx);
        let rules = app.expression_rules(&core.server);
        slot(ui, page, &rules, (counts, index)).unwrap_or_else(empty)
    })
    .into_any_element()
}
