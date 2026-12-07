use gpui::{
    AnyElement, Div, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::chat::ServerEmoji;
use selixyyap_gpui_kit::metrics;

use crate::{
    common::{Ui, label},
    pages::server::expressions::emoji::list::{NAME_COLUMN, RENAME},
};

fn written(ui: Ui<'_>, name: &str) -> Div {
    let plain = |words: String| label(ui, words).font_weight(FontWeight::NORMAL);
    let colon = || plain(":".into()).text_color(ui.ink(|theme| theme.muted));
    div()
        .flex()
        .gap(px(metrics::EMOJI_COLON_GAP))
        .pl(px(metrics::EMOJI_COLON_GAP))
        .child(colon())
        .child(plain(name.to_owned()))
        .child(colon())
}

pub(super) fn name(
    ui: Ui<'_>,
    listed: &ServerEmoji,
    (may_change, index): (bool, usize),
) -> AnyElement {
    let editing = ui
        .screen
        .local
        .renaming
        .as_ref()
        .is_some_and(|(id, _)| *id == listed.id);
    let input = ui
        .screen
        .fields
        .input(RENAME, &listed.id)
        .filter(|_| editing);
    if let Some(input) = input {
        return div()
            .flex_none()
            .w(px(NAME_COLUMN))
            .child(input)
            .into_any_element();
    }
    let cell = div()
        .id(("emoji-name", index))
        .flex_none()
        .w(px(NAME_COLUMN))
        .px(px(metrics::SPACE_XS))
        .py(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_XS))
        .child(written(ui, &listed.name));
    if !may_change {
        return cell.into_any_element();
    }
    let hover = ui.ink(|theme| theme.field);
    let screen = ui.handle.screen();
    let (id, written) = (listed.id.clone(), listed.name.clone());
    cell.cursor_text()
        .hover(move |style| style.bg(hover))
        .on_click(move |_, window, cx| {
            let (id, written) = (id.clone(), written.clone());
            screen
                .update(cx, |screen, cx| screen.rename(id, written, window, cx))
                .ok();
        })
        .into_any_element()
}
