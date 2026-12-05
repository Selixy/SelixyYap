use std::sync::Arc;

use gpui::{
    AnyElement, Corners, Img, IntoElement, ObjectFit, ParentElement, RenderImage, Styled,
    StyledImage, div, img, px,
};
use selixyyap_chat_core::{ChatContext, PREVIEW_PREFIX, held, moving};
use selixyyap_core::chat::{ChatMessage, emoji_picture_of};
use selixyyap_gpui_kit::Twemoji;

pub(crate) fn preview(
    ctx: &ChatContext,
    message: &ChatMessage,
    index: usize,
) -> Option<Arc<RenderImage>> {
    let picture = message.attachments.get(index)?.preview.as_ref()?;
    let (item, width, height) = (&message.item, picture.width, picture.height);
    let key = format!("{PREVIEW_PREFIX}{item}/{index}/{width}x{height}");
    ctx.pictures.get(&key).or_else(|| {
        ctx.pictures.insert(&key, picture);
        ctx.pictures.get(&key)
    })
}

pub(crate) fn filling(image: Arc<RenderImage>) -> Img {
    img(image).size_full().object_fit(ObjectFit::Cover)
}

pub fn emoji(ctx: &ChatContext, message: &ChatMessage, key: &str, size: f32) -> AnyElement {
    let custom = message.emoji.iter().find(|emoji| emoji.text == key);
    let url = custom
        .map(|emoji| emoji.picture.clone())
        .or_else(|| emoji_picture_of(key));
    let shown = url.as_deref().and_then(|url| ctx.pictures.get_moving(url));
    match shown {
        Some(picture) => div()
            .size(px(size))
            .flex_none()
            .child(match ctx.still_emoji {
                true => held("emoji", picture, ObjectFit::Contain, Corners::default())
                    .into_any_element(),
                false => moving("emoji", picture, ObjectFit::Contain, Corners::default())
                    .into_any_element(),
            })
            .into_any_element(),
        None if url.is_none() => Twemoji::new(key.to_owned(), size).into_any_element(),
        None => div().size(px(size)).flex_none().into_any_element(),
    }
}
