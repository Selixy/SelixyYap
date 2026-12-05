use gpui::{App, Entity};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton};
use selixyyap_gpui_session::Session;

use crate::common::dispatch;

pub fn call_buttons(session: &Entity<Session>, cx: &App) -> Vec<IconButton> {
    let state = session.read(cx).state();
    let Some(room) = state.selected_room() else {
        return Vec::new();
    };
    let here = state.voice.room.as_deref() == Some(room.id.as_str());
    if !(room.direct && room.capabilities.dm_calls) || room.request || here {
        return Vec::new();
    }
    let going = !room.people.is_empty();
    let can_join = state.can_join_voice(&room.id);
    let label = if going {
        tr("header.join_voice_call")
    } else {
        tr("header.start_voice_call")
    };
    let button = |id: &'static str, icon, label, action: fn(String) -> Action| {
        let (session, room) = (session.clone(), room.id.clone());
        IconButton::new(id, icon)
            .size(ButtonSize::Sm)
            .tooltip(label)
            .disabled(!can_join)
            .on_click(move |_, _, cx| dispatch(&session, action(room.clone()), cx))
    };
    let mut buttons = vec![button(
        "call-start",
        Icon::Phone,
        label,
        Action::RequestJoinVoice,
    )];
    if !going {
        let label = tr("header.start_video_call");
        buttons.push(button(
            "call-start-video",
            Icon::Video,
            label,
            Action::StartVideoCall,
        ));
    }
    buttons
}
