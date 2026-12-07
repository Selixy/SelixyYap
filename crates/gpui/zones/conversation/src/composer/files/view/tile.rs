use std::sync::Arc;

use gpui::{
    AnyElement, App, Corners, Entity, FontWeight, IntoElement, ObjectFit, ParentElement,
    RenderImage, Styled, div, px,
};
use selixyyap_core::{
    application::Action,
    chat::{Staged, file_size},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{
    ButtonSize, Glyph, Icon, IconButton, Motion, animated, color, metrics, theme,
};
use selixyyap_gpui_session::Session;

use crate::{composer::files::Files, conversation::common::sends};

const TILE: f32 = 200.0;

fn face(image: Option<&Arc<RenderImage>>, covered: bool, cx: &App) -> AnyElement {
    let theme = theme(cx);
    let frame = div()
        .flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_XS));
    let icon = if covered { Icon::EyeOff } else { Icon::File };
    match image.filter(|_| !covered) {
        Some(image) => frame
            .child(animated(
                "upload-picture",
                Motion::Media,
                image.clone(),
                ObjectFit::Contain,
                Corners::default(),
            ))
            .into_any_element(),
        None => frame
            .bg(color(theme.sunken))
            .child(Glyph::new(icon).color(color(theme.muted)))
            .into_any_element(),
    }
}

fn tools(session: &Entity<Session>, index: usize, file: &Staged, spoilers: bool) -> gpui::Div {
    let spoil = spoilers.then(|| {
        let (icon, key) = if file.spoiler {
            (Icon::EyeOff, "uploads.stop_covering")
        } else {
            (Icon::Eye, "uploads.mark_as_a_spoiler")
        };
        IconButton::new(("upload-spoiler", index), icon)
            .size(ButtonSize::Xs)
            .tooltip(i18n::fill(tr(key), &[&file.name]))
            .on_click(sends(session, move || Action::ToggleSpoiler(index)))
    });
    let remove = IconButton::new(("upload-remove", index), Icon::X)
        .size(ButtonSize::Xs)
        .tooltip(i18n::fill(tr("common.remove_2"), &[&file.name]))
        .on_click(sends(session, move || Action::Unstage(index)));
    div().flex().justify_end().children(spoil).child(remove)
}

pub(super) fn tile(files: &Files, index: usize, file: &Staged, cx: &App) -> impl IntoElement {
    let theme = theme(cx);
    let image = files.previews.get(&file.path).and_then(Option::as_ref);
    div()
        .flex()
        .flex_col()
        .flex_none()
        .size(px(TILE))
        .p(px(metrics::SPACE_XS))
        .gap(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(theme.line))
        .bg(color(theme.raised))
        .child(tools(&files.session, index, file, files.spoilers))
        .child(face(image, file.spoiler, cx))
        .child(
            div()
                .truncate()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(theme.text))
                .child(file.name.clone()),
        )
        .child(
            div()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .line_height(px(metrics::TINY_LINE_HEIGHT))
                .text_color(color(theme.muted))
                .child(file_size(file.size)),
        )
}
