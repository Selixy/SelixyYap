use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, ObjectFit, ParentElement, Styled, StyledImage,
    div, img, px,
};
use selixyyap_chat::Pictures;
use selixyyap_core::{chat::ShownEmoji, i18n::tr};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};
use selixyyap_side::Card;

const PILL: f32 = 20.0;
const PILL_EMOJI: f32 = 12.0;
const PICTURE: f32 = 72.0;

pub(super) fn emoji(shown: &ShownEmoji, size: f32, pictures: &Pictures) -> AnyElement {
    let picture = shown.picture.as_deref().and_then(|url| pictures.get(url));
    match picture {
        Some(picture) => img(picture)
            .size(px(size))
            .flex_none()
            .object_fit(ObjectFit::Contain)
            .into_any_element(),
        None if shown.picture.is_some() => div().size(px(size)).into_any_element(),
        None => div()
            .flex_none()
            .text_size(px(size))
            .child(shown.text.clone())
            .into_any_element(),
    }
}

pub(super) fn tags(card: &Card, pictures: &Pictures, cx: &App) -> Option<Div> {
    if !card.pinned && card.tags.is_empty() {
        return None;
    }
    let theme = theme(cx);
    let pin = card.pinned.then(|| {
        Glyph::new(Icon::Pin)
            .size(metrics::ICON_SMALL)
            .color(color(theme.muted))
    });
    let pill = || {
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XXS))
            .h(px(PILL))
            .px(px(metrics::SPACE_XS))
            .rounded_full()
            .bg(color(theme.raised))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(color(theme.secondary))
    };
    let pills = card.tags.iter().map(|(name, shown)| {
        let shown = shown.as_ref();
        pill()
            .children(shown.map(|shown| emoji(shown, PILL_EMOJI, pictures)))
            .child(name.clone())
    });
    let more = (card.more_tags > 0).then(|| pill().child(format!("+{}", card.more_tags)));
    let row = div()
        .flex()
        .items_center()
        .overflow_hidden()
        .gap(px(metrics::SPACE_XXS))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .children(pin)
        .children(pills)
        .children(more);
    Some(row)
}

pub(super) fn thumbnail(url: &str, spoiler: bool, pictures: &Pictures, cx: &App) -> Div {
    let theme = theme(cx);
    let frame = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(PICTURE))
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_SM))
        .bg(color(theme.raised));
    if spoiler {
        return frame
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .font_weight(FontWeight::BOLD)
            .text_color(color(theme.muted))
            .child(tr("common.spoiler"));
    }
    frame.children(pictures.get(url).map(|picture| {
        img(picture)
            .size_full()
            .rounded(px(metrics::RADIUS_SM))
            .object_fit(ObjectFit::Cover)
    }))
}
