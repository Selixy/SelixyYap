use gpui::{App, Div, ImageSource, ObjectFit, ParentElement, Styled, StyledImage, div, img, px};
use selixyyap_chat::ChatContext;
use selixyyap_core::{
    application::ProfileView,
    chat::{Wishlist, WishlistItem},
    i18n::tr,
};
use selixyyap_gpui_kit::{Spinner, color, metrics, theme};

use super::empty::empty;

fn tile(item: &WishlistItem, chat: &ChatContext, cx: &App) -> Div {
    let art = item
        .picture
        .as_deref()
        .and_then(|url| chat.pictures.get(url))
        .map(|picture| {
            img(ImageSource::Render(picture))
                .size_full()
                .object_fit(ObjectFit::Cover)
        });
    div()
        .size(px(metrics::PROFILE_WISHLIST_TILE))
        .rounded(px(metrics::RADIUS_MD))
        .overflow_hidden()
        .bg(color(theme(cx).raised))
        .children(art)
}

pub fn wishlist(view: &ProfileView, chat: &ChatContext, cx: &App) -> Div {
    match &view.profile.wishlist {
        Wishlist::Loaded(items) if !items.is_empty() => div()
            .flex()
            .flex_wrap()
            .gap(px(metrics::SPACE_MD))
            .children(items.iter().map(|item| tile(item, chat, cx))),
        Wishlist::Loaded(_) => empty(tr("profile.full.nothing_on_their_wishlist"), cx),
        Wishlist::Hidden => empty(tr("profile.look.this_wishlist_is_private"), cx),
        Wishlist::Failed => empty(tr("profile.look.couldn_t_load_the_wishlist"), cx),
        Wishlist::Unasked | Wishlist::Loading => div().child(Spinner::new("wishlist-loading")),
    }
}
