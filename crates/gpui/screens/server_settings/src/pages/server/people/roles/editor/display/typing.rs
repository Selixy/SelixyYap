use gpui::Context;
use selixyyap_core::application::{Action, RoleInput};
use selixyyap_server_settings::hex_colour;

use crate::{pages::server::people::roles::EMOJI, root::ServerSettings};

pub(crate) fn typed_hex(
    screen: &mut ServerSettings,
    item: &str,
    text: String,
    _: &mut Context<'_, ServerSettings>,
) {
    screen.local.hex = Some((item.to_owned(), text));
}

pub(crate) fn typed_emoji(
    screen: &mut ServerSettings,
    _: &str,
    text: String,
    cx: &mut Context<'_, ServerSettings>,
) {
    screen.local.emoji = text;
    cx.notify();
}

pub(crate) fn submit_hex(
    screen: &mut ServerSettings,
    _: &str,
    cx: &mut Context<'_, ServerSettings>,
) {
    let typed = screen.local.hex.take();
    if let Some(colour) = typed.and_then(|(_, text)| hex_colour(&text)) {
        screen.dispatch(Action::Roles(RoleInput::Color(colour)), cx);
    }
}

pub(crate) fn submit_emoji(
    screen: &mut ServerSettings,
    _: &str,
    cx: &mut Context<'_, ServerSettings>,
) {
    let emoji = std::mem::take(&mut screen.local.emoji);
    if emoji.trim().is_empty() {
        return;
    }
    if let Some(input) = screen.fields.input(EMOJI, "") {
        input.update(cx, |input, cx| input.set_text("", cx));
    }
    screen.dispatch(Action::Roles(RoleInput::Emoji(emoji)), cx);
}
