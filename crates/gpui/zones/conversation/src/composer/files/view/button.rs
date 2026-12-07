use gpui::{Context, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};

use super::menu::menu;
use crate::composer::Composer;

const BUTTON_TOP: f32 = 12.0;
const BUTTON_LEFT: f32 = 11.0;

pub(in crate::composer) fn attach(
    composer: &Composer,
    cx: &mut Context<'_, Composer>,
) -> impl IntoElement + use<> {
    let open = composer.more;
    let toggle = cx.listener(move |composer, _, _, cx| {
        composer.more = !open;
        cx.notify();
    });
    let button = IconButton::new("composer-attach", Icon::ComposerPlus)
        .size(ButtonSize::Sm)
        .plain()
        .selected(open)
        .tooltip(tr("composer.more_message_options"))
        .on_click(toggle);
    let anchor = div()
        .relative()
        .size(px(metrics::BUTTON_SM))
        .child(button)
        .children(open.then(|| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .child(menu(composer, cx))
        }));
    div()
        .flex_none()
        .pt(px(BUTTON_TOP))
        .pl(px(BUTTON_LEFT))
        .child(anchor)
}
