use gpui::{InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};

const HELP_URL: &str = "https://support.discord.com";

pub(in crate::window::frame::title) fn help_button() -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .px(px(metrics::SPACE_XXS))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            IconButton::new("title-help", Icon::HelpCircle)
                .size(ButtonSize::Xs)
                .plain()
                .tooltip(tr("window_bar.help"))
                .on_click(|_, _, cx| cx.open_url(HELP_URL)),
        )
}
