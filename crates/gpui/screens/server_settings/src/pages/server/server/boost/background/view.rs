use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{BoostPage, ServerSettings},
    chat::ServerPicture,
};
use selixyyap_gpui_kit::metrics;

use super::{
    actions::actions,
    head::{head, note_end, recommended},
};
use crate::{
    common::{Ui, note, picked, picture},
    pages::server::server::boost::locked::locked,
};

pub(in crate::pages::server::server::boost) struct Background {
    pub kind: ServerPicture,
    pub level: u8,
    pub heading: &'static str,
    pub about: &'static str,
    pub words: &'static str,
    pub help: (&'static str, &'static str),
}

fn preview(ui: Ui<'_>, page: &BoostPage, kind: ServerPicture) -> AnyElement {
    let (url, new) = page.picture(kind);
    let size = (
        metrics::BOOST_PREVIEW_WIDTH,
        metrics::BOOST_PREVIEW_HEIGHT,
        metrics::RADIUS_MD,
    );
    match new {
        Some(new) => picked(ui, new, size),
        None if !page.unlocked(kind) && url.is_none() => locked(ui, kind, size),
        None => picture(ui, url, size, None),
    }
}

pub(in crate::pages::server::server::boost) fn background(
    ui: Ui<'_>,
    core: &ServerSettings,
    page: &BoostPage,
    shown: Background,
) -> AnyElement {
    let ready = !core.saving && core.reading.is_none();
    let kind = shown.kind;
    let left = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_XS))
        .child(head(ui, shown.heading, shown.level))
        .child(note(ui, shown.about))
        .child(recommended(ui, shown.words, shown.help).pr(px(note_end(kind))))
        .child(actions(ui, page, kind, ready));
    div()
        .flex()
        .items_start()
        .gap(px(metrics::BOOST_COLUMN_GAP))
        .child(left)
        .child(preview(ui, page, kind))
        .into_any_element()
}
