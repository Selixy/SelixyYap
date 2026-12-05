use gpui::{App, ClickEvent, Window};

pub(crate) const DISCORD_ACCOUNT: &str = "https://discord.com/channels/@me";
pub(crate) const SUPPORT: &str = "https://support.discord.com";

pub(crate) fn open_account(_: &ClickEvent, _: &mut Window, cx: &mut App) {
    cx.open_url(DISCORD_ACCOUNT);
}

pub(crate) fn open_support(_: &ClickEvent, _: &mut Window, cx: &mut App) {
    cx.open_url(SUPPORT);
}
