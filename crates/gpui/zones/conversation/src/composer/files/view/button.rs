use gpui::{Entity, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton};
use selixyyap_gpui_session::Session;

use crate::composer::files::pick;

const BUTTON_TOP: f32 = 12.0;
const BUTTON_LEFT: f32 = 11.0;

pub(in crate::composer) fn attach(session: &Entity<Session>, enabled: bool) -> impl IntoElement {
    let session = session.clone();
    let button = IconButton::new("composer-attach", Icon::Plus)
        .size(ButtonSize::Sm)
        .plain()
        .tooltip(tr("common.attach_files"))
        .disabled(!enabled)
        .on_click(move |_, _, cx| pick(session.clone(), cx));
    div()
        .flex_none()
        .pt(px(BUTTON_TOP))
        .pl(px(BUTTON_LEFT))
        .child(button)
}
