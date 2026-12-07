use selixyyap_core::{
    chat::Friend,
    selixyyap_discord::activity::{Activity, Kind},
};
use selixyyap_gpui_kit::Icon;

pub fn current_activity(friend: &Friend) -> Option<&Activity> {
    friend
        .activities
        .iter()
        .find(|activity| activity.kind != Kind::Hang)
}

pub fn activity_glyph(kind: Kind) -> Icon {
    match kind {
        Kind::Listening => Icon::Music,
        Kind::Watching | Kind::Streaming => Icon::Tv,
        Kind::Competing => Icon::Trophy,
        Kind::Playing | Kind::Hang => Icon::Gamepad,
    }
}

pub(super) fn custom_status(friend: &Friend) -> Option<&str> {
    let text = friend.activity.as_deref()?;
    let own = current_activity(friend).and_then(Activity::line);
    (own.as_deref() != Some(text)).then_some(text)
}
