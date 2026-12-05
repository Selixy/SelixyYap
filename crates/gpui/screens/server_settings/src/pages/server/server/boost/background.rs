use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, BoostPage, ServerSettings},
    chat::ServerPicture,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{ButtonKind, Glyph, Icon, metrics};

use crate::common::{Ui, button, heading, note, picked, picture};

pub(super) struct Background {
    pub kind: ServerPicture,
    pub level: u8,
    pub heading: &'static str,
    pub about: &'static str,
    pub words: &'static str,
}

fn badge(ui: Ui<'_>, level: u8) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_XS))
        .bg(ui.ink(|theme| theme.hover))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ui.ink(|theme| theme.text))
        .child(
            Glyph::new(Icon::Boost)
                .size(metrics::ICON_SMALL)
                .color(ui.ink(|theme| theme.text)),
        )
        .child(fill(tr("server_settings.boost.level_badge"), &[&level]))
        .into_any_element()
}

pub(super) fn background(
    ui: Ui<'_>,
    core: &ServerSettings,
    page: &BoostPage,
    shown: Background,
) -> AnyElement {
    let ready = !core.saving && core.reading.is_none();
    let kind = shown.kind;
    let (url, new) = page.picture(kind);
    let unlocked = page.unlocked(kind);
    let size = (
        metrics::BOOST_PREVIEW_WIDTH,
        metrics::BOOST_PREVIEW_HEIGHT,
        metrics::RADIUS_SM,
    );
    let empty = (!unlocked && url.is_none()).then(|| {
        Glyph::new(Icon::Lock)
            .size(metrics::ICON)
            .color(ui.ink(|theme| theme.secondary))
            .into_any_element()
    });
    let preview = match new {
        Some(new) => picked(ui, new, size),
        None => picture(ui, url, size, empty),
    };
    let upload = if unlocked {
        button(
            ("boost-upload", kind as usize),
            tr("server_settings.profile.upload_background"),
            ButtonKind::Primary,
            ready.then(|| ui.handle.act(move |screen, _, cx| screen.pick(kind, cx))),
        )
    } else {
        button(
            ("boost-upload", kind as usize),
            tr("server_settings.boost.unlock_with_boost"),
            ButtonKind::Secondary,
            None::<fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App)>,
        )
        .icon(Icon::Boost)
    };
    let remove = (url.is_some() || new.is_some()).then(|| {
        button(
            ("boost-remove", kind as usize),
            tr("server_settings.profile.remove_background"),
            ButtonKind::SecondaryDanger,
            ready.then(|| ui.handle.send(move || Action::RemoveServerPicture(kind))),
        )
    });
    let head = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .child(heading(ui, shown.heading))
        .child(badge(ui, shown.level));
    let left = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_XS))
        .child(head)
        .child(note(ui, shown.about))
        .child(note(ui, shown.words))
        .child(
            div()
                .flex()
                .gap(px(metrics::SPACE_XS))
                .pt(px(metrics::SPACE_XS))
                .child(upload)
                .children(remove),
        );
    div()
        .flex()
        .gap(px(metrics::SPACE_LG))
        .child(left)
        .child(preview)
        .into_any_element()
}
