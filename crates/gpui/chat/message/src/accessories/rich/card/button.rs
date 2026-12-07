use gpui::{AnyElement, App, IntoElement, ParentElement, SharedString, Styled, div};
use selixyyap_chat_core::{ChatContext, ChatEvent, Surface};
use selixyyap_core::{
    chat::{ButtonStyle, CardButton},
    links::leave,
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Icon, color, lone_emoji, metrics, theme};

pub(super) fn button(ctx: &ChatContext, key: String, found: &CardButton, cx: &App) -> AnyElement {
    let kind = match found.style {
        ButtonStyle::Primary => ButtonKind::Primary,
        ButtonStyle::Danger => ButtonKind::Danger,
        ButtonStyle::Success
        | ButtonStyle::Secondary
        | ButtonStyle::Link
        | ButtonStyle::Premium => ButtonKind::Secondary,
    };
    let mut shown = Button::new(SharedString::from(key), found.label.clone())
        .kind(kind)
        .size(ButtonSize::Sm)
        .disabled(found.disabled);
    if let Some(emoji) = &found.emoji {
        shown = shown.emoji(lone_emoji(emoji.clone(), metrics::BUTTON_EMOJI));
    }
    if found.style == ButtonStyle::Success {
        shown = shown.bg(color(theme(cx).live));
    }
    if let Some(url) = &found.url {
        shown = shown.trailing_icon(Icon::ExternalLink);
        if ctx.surface != Surface::Preview {
            let (ctx, event) = (
                ctx.clone(),
                ChatEvent::Url(leave(&found.label, url).into_owned()),
            );
            shown = shown.on_click(move |_, window, cx| {
                cx.stop_propagation();
                ctx.emit(&event, window, cx);
            });
        }
    }
    div().child(shown).into_any_element()
}
