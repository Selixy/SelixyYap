use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Application, EmojiPage, ExpressionRules, ServerSettings, SettingsPage},
    i18n::tr,
};
use selixyyap_gpui_kit::{ScrolledList, metrics};
use selixyyap_gpui_session::Session;

use super::{
    counts::{Counts, Slot},
    row::emoji_row,
};
use crate::{
    common::{Handle, Ui, note, section_title},
    pages::server::expressions::shared::slots,
};

pub(super) const ROW: f32 = 52.0;

fn heading_row(ui: Ui<'_>, page: &EmojiPage, animated: bool) -> AnyElement {
    let title = if animated {
        tr("server_settings.expressions.animated_emoji")
    } else {
        tr("common.emoji")
    };
    div()
        .flex()
        .flex_col()
        .justify_end()
        .h(px(ROW))
        .px(px(metrics::SPACE_XS))
        .pb(px(metrics::SPACE_XS))
        .child(section_title(ui, title))
        .child(note(ui, slots(page.free(animated))))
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
        Slot::Emoji(animated, nth) => {
            let listed = page
                .emojis
                .iter()
                .rev()
                .filter(|emoji| emoji.animated == animated)
                .nth(nth)?;
            Some(emoji_row(ui, listed, rules, index))
        }
    }
}

pub(crate) fn emoji_list(ui: Ui<'_>, page: &EmojiPage) -> AnyElement {
    let counts = Counts::of(page);
    let session = ui.handle.session().clone();
    let screen = ui.handle.screen();
    let chat = ui.chat.clone();
    ScrolledList::new("emoji-list", counts.len(), move |range, window, cx| {
        Session::sync_later(&session, window);
        let Some(entity) = screen.upgrade() else {
            return Vec::new();
        };
        let handle = Handle::new(session.clone(), screen.clone());
        let app = session.read(cx).app();
        let Some((core, page)) = current(app) else {
            return Vec::new();
        };
        let ui = Ui::new(entity.read(cx), app, &chat, &handle, cx);
        let rules = app.expression_rules(&core.server);
        range
            .filter_map(|index| slot(ui, page, &rules, (counts, index)))
            .collect()
    })
    .into_any_element()
}
