use gpui::{
    AnyElement, App, Div, FontWeight, ImageSource, IntoElement, ObjectFit, ParentElement, Styled,
    StyledImage, div, img, px,
};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{
    chat::{Profile, ProfileServer},
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;

use super::row::row;
use crate::overlay::card::tabs::stuff::empty;

fn icon(index: usize, server: &ProfileServer, chat: &ChatContext) -> AnyElement {
    let url = server.icon.as_deref();
    match url.and_then(|url| chat.pictures.get(url)) {
        Some(picture) => img(ImageSource::Render(picture))
            .flex_none()
            .size(px(metrics::AVATAR))
            .rounded(px(metrics::RADIUS_MD))
            .object_fit(ObjectFit::Cover)
            .into_any_element(),
        None => Avatar::new(("server", index), server.name.clone(), chat.clone())
            .size(metrics::AVATAR)
            .picture(url)
            .into_any_element(),
    }
}

fn nick(index: usize, nick: &str, profile: &Profile, chat: &ChatContext) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .h(px(metrics::TINY_LINE_HEIGHT))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .font_weight(FontWeight::MEDIUM)
        .child(
            Avatar::new(("server-nick", index), nick.to_owned(), chat.clone())
                .size(metrics::PROFILE_MUTUAL_FACE)
                .picture(profile.avatar.as_deref()),
        )
        .child(div().truncate().child(nick.to_owned()))
}

pub fn servers(profile: &Profile, chat: &ChatContext, cx: &App) -> Div {
    if profile.servers.is_empty() {
        return empty(tr("profile.look.no_mutual_servers"), cx);
    }
    let rows = profile.servers.iter().enumerate().map(|(index, server)| {
        let under = server
            .nick
            .as_deref()
            .map(|name| nick(index, name, profile, chat));
        let name = div().truncate().child(server.name.clone());
        row(icon(index, server, chat), name.into_any_element(), under)
    });
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::PROFILE_MUTUAL_ROW_GAP))
        .children(rows)
}
