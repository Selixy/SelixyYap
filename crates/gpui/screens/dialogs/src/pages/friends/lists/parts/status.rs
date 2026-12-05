// Le texte d'état d'un ami : activité en cours, émoji et texte personnalisés, ou présence.

use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div, px,
};
use selixyyap_chat::{ChatContext, people::rich};
use selixyyap_core::{
    chat::{Friend, Presence},
    i18n::tr,
    selixyyap_discord::activity::{Activity, Kind},
};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, speaker_color, theme};

fn presence(friend: &Friend) -> &'static str {
    match friend.presence {
        Some(Presence::Online | Presence::Mobile) => tr("common.online"),
        Some(Presence::Idle) => tr("status.idle"),
        Some(Presence::DoNotDisturb) => tr("status.do_not_disturb"),
        _ => tr("status.offline"),
    }
}

pub(in crate::pages::friends) fn current(friend: &Friend) -> Option<&Activity> {
    friend
        .activities
        .iter()
        .find(|activity| activity.kind != Kind::Hang)
}

pub(in crate::pages::friends) fn glyph(kind: Kind) -> Icon {
    match kind {
        Kind::Listening => Icon::Music,
        Kind::Watching | Kind::Streaming => Icon::Tv,
        Kind::Competing => Icon::Trophy,
        Kind::Playing | Kind::Hang => Icon::Gamepad,
    }
}

fn custom(friend: &Friend) -> Option<&str> {
    let text = friend.activity.as_deref()?;
    let own = current(friend).and_then(Activity::line);
    (own.as_deref() != Some(text)).then_some(text)
}

fn custom_row(text: &str, chat: &ChatContext) -> Div {
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    div()
        .flex()
        .items_center()
        .min_w_0()
        .child(rich(chat, words).side(metrics::STATUS_EMOJI))
}

fn in_voice(cx: &App) -> AnyElement {
    let ink = color(theme(cx).muted);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .child(
            Glyph::new(Icon::Volume2)
                .size(metrics::ICON_TINY)
                .color(speaker_color(cx)),
        )
        .child(
            div()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink)
                .child(tr("active_now.in_a_voice_channel")),
        )
        .into_any_element()
}

pub(in crate::pages::friends) fn status(
    friend: &Friend,
    voice: bool,
    chat: &ChatContext,
    cx: &App,
) -> impl IntoElement {
    let row = div()
        .flex()
        .items_center()
        .min_w_0()
        .gap(px(metrics::SPACE_XXS));
    let playing = current(friend).map(|activity| {
        div()
            .flex()
            .items_center()
            .flex_none()
            .gap(px(metrics::SPACE_XXS))
            .child(
                Glyph::new(glyph(activity.kind))
                    .size(metrics::ICON_SMALL)
                    .color(color(theme(cx).live)),
            )
            .child(activity.name.to_string())
    });
    let shown = custom(friend);
    let voice = voice && playing.is_none();
    match (playing, shown) {
        (None, None) if !voice => row.child(presence(friend)),
        (playing, shown) => {
            let bullet = (playing.is_some() || voice) && shown.is_some();
            row.children(playing)
                .children(voice.then(|| in_voice(cx)))
                .children((voice && shown.is_none()).then(|| presence(friend)))
                .children(bullet.then(|| "\u{2022}"))
                .children(shown.map(|text| custom_row(text, chat)))
        }
    }
}
