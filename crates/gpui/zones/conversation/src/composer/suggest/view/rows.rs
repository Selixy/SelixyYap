use gpui::{
    AnyElement, Context, Corners, Hsla, IntoElement, ObjectFit, ParentElement, SharedString,
    Styled, div, px,
};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{emoji::Found, i18n::tr, mention::Candidate};
use selixyyap_gpui_kit::{
    Glyph, Icon, ListItem, Motion, animated, color, metrics, rgb_color, theme,
};

use crate::composer::suggest::Suggest;

pub(super) const FACE: f32 = 24.0;
const EMOJI_FACE: f32 = 20.0;
const GROUP_OPACITY: f32 = 0.2;

pub(super) fn row(
    id: &'static str,
    index: usize,
    lit: usize,
    cx: &Context<'_, Suggest>,
) -> ListItem {
    ListItem::new((id, index))
        .selected(index == lit)
        .on_click(cx.listener(move |suggest, _, _, cx| suggest.pick(index, cx)))
}

pub(super) fn detail(words: impl Into<SharedString>, cx: &Context<'_, Suggest>) -> gpui::Div {
    div()
        .flex_none()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme(cx).muted))
        .child(words.into())
}

pub(super) fn disc(ground: Hsla, face: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(FACE))
        .rounded_full()
        .bg(ground)
        .child(face)
        .into_any_element()
}

fn channel_icon(voice: bool, ink: Hsla) -> AnyElement {
    let icon = if voice { Icon::Volume2 } else { Icon::Hash };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(FACE))
        .child(Glyph::new(icon).size(metrics::ICON_MEDIUM).color(ink))
        .into_any_element()
}

pub(super) fn mention(
    row: ListItem,
    candidate: &Candidate,
    ctx: &ChatContext,
    cx: &Context<'_, Suggest>,
) -> ListItem {
    let theme = theme(cx);
    let role = candidate.color.map(rgb_color);
    let face = if !candidate.group {
        Avatar::new(
            SharedString::from(format!("mention-face-{}", candidate.mention)),
            candidate.name.clone(),
            ctx.clone(),
        )
        .size(FACE)
        .picture(candidate.avatar.as_deref())
        .into_any_element()
    } else {
        let ink = role.unwrap_or(color(theme.secondary));
        if candidate.channel {
            channel_icon(candidate.voice, ink)
        } else {
            let ground = role.unwrap_or(color(theme.muted)).opacity(GROUP_OPACITY);
            let sigil = div().text_color(ink).child(candidate.sigil().to_string());
            disc(ground, sigil)
        }
    };
    let more = match candidate.mention.as_str() {
        "@everyone" => tr("suggest.everyone_in_this_channel").to_owned(),
        "@here" => tr("suggest.everyone_online_here").to_owned(),
        _ => candidate.username.clone().unwrap_or_default(),
    };
    let name = div()
        .text_color(role.unwrap_or(color(theme.text)))
        .child(candidate.name.clone());
    row.leading(face).label(name).trailing(detail(more, cx))
}

pub(super) fn emoji(
    row: ListItem,
    found: &Found,
    picture: Option<&str>,
    ctx: &ChatContext,
) -> ListItem {
    let face = match picture {
        Some(url) => div()
            .size(px(EMOJI_FACE))
            .flex_none()
            .children(ctx.pictures.get(url).map(|image| {
                let id = SharedString::from(url.to_owned());
                animated(
                    id,
                    Motion::Emoji,
                    image,
                    ObjectFit::Contain,
                    Corners::default(),
                )
            })),
        None => div()
            .size(px(EMOJI_FACE))
            .flex_none()
            .text_size(px(metrics::ICON_MEDIUM))
            .child(found.key.clone()),
    };
    row.leading(face).label(found.name.clone())
}
