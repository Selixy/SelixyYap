use std::sync::Arc;

use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_core::{
    chat::{Friend, Presence},
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, color, metrics, theme};

use super::{
    activity::{activity_glyph, current_activity, custom_status},
    voice::in_voice,
};

#[derive(Clone, Copy)]
pub struct FriendLine<'a> {
    pub voice: Option<&'a (Arc<str>, bool)>,
    pub presence: bool,
}

fn presence_words(friend: &Friend) -> &'static str {
    match friend.presence {
        Some(Presence::Online | Presence::Mobile) => tr("common.online"),
        Some(Presence::Idle) => tr("status.idle"),
        Some(Presence::DoNotDisturb) => tr("status.do_not_disturb"),
        _ => tr("status.offline"),
    }
}

fn writes_presence(shown: FriendLine<'_>, playing: bool, custom: bool) -> bool {
    shown.presence && shown.voice.is_none() && !playing && !custom
}

fn custom_row(text: &str) -> Div {
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    div().flex().items_center().min_w_0().child(words)
}

pub fn friend_line(friend: &Friend, shown: FriendLine<'_>, cx: &App) -> Option<Div> {
    let row = div()
        .flex()
        .items_center()
        .min_w_0()
        .gap(px(metrics::SPACE_XXS));
    let playing = current_activity(friend).map(|activity| {
        div()
            .flex()
            .items_center()
            .flex_none()
            .gap(px(metrics::SPACE_XXS))
            .child(
                Glyph::new(activity_glyph(activity.kind))
                    .size(metrics::ICON_SMALL)
                    .color(color(theme(cx).live)),
            )
            .child(activity.name.to_string())
    });
    let custom = custom_status(friend);
    let voice = shown.voice.filter(|_| playing.is_none());
    if playing.is_none() && custom.is_none() && voice.is_none() {
        let alone = writes_presence(shown, false, false);
        return alone.then(|| row.child(presence_words(friend)));
    }
    let bullet = (playing.is_some() || voice.is_some()) && custom.is_some();
    Some(
        row.children(playing)
            .children(voice.map(|place| in_voice(place.1, cx)))
            .children(bullet.then_some("\u{2022}"))
            .children(custom.map(custom_row)),
    )
}

#[cfg(test)]
mod tests {
    use super::{Arc, FriendLine, writes_presence};

    #[test]
    fn a_voice_channel_is_written_without_the_presence() {
        let lounge = (Arc::<str>::from("Lounge"), false);
        let shown = |voice| FriendLine {
            voice,
            presence: true,
        };
        assert!(writes_presence(shown(None), false, false));
        assert!(!writes_presence(shown(Some(&lounge)), false, false));
    }
}
