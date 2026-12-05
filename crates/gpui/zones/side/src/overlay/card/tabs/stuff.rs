use gpui::{App, Div, ImageSource, ObjectFit, ParentElement, Styled, StyledImage, div, img, px};
use selixyyap_chat::ChatContext;
use selixyyap_core::{
    application::ProfileView,
    chat::{Wishlist, WishlistItem},
    i18n::tr,
};
use selixyyap_gpui_kit::{Spinner, color, metrics, theme};

const TILE: f32 = 133.;
const ROW_ART: f32 = 40.;

fn empty(words: &str, cx: &App) -> Div {
    div()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme(cx).secondary))
        .child(words.to_owned())
}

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
        .size(px(TILE))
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

pub fn activity(view: &ProfileView, chat: &ChatContext, cx: &App) -> Div {
    let recent = &view.profile.recent;
    if recent.is_empty() {
        return empty(tr("profile.full.nothing_going_on_right_now"), cx);
    }
    let rows = recent.iter().map(|entry| {
        let art = entry
            .picture
            .as_deref()
            .and_then(|url| chat.pictures.get(url))
            .map(|picture| {
                img(ImageSource::Render(picture))
                    .size(px(ROW_ART))
                    .object_fit(ObjectFit::Cover)
                    .rounded(px(metrics::RADIUS_XS))
            });
        div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_SM))
            .p(px(metrics::SPACE_XS))
            .rounded(px(metrics::RADIUS_SM))
            .bg(color(theme(cx).raised))
            .children(art)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(div().truncate().child(entry.title.clone()))
                    .child(div().truncate().child(entry.subtitle.clone())),
            )
    });
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XS))
        .children(rows)
}
