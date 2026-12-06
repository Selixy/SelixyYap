use gpui::{AnyElement, App, ClickEvent, ElementId, IntoElement, SharedString, Window};
use selixyyap_core::{
    i18n::{fill, tr},
    sounds::{self, Sound},
};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton};
use selixyyap_settings::SOUNDS;

use crate::common::{Toggle, Ui, divided, link, note, setting_row};

const SOUNDS_SHOWN: usize = 4;
const FOLD_NAMES: usize = 3;

fn name_key(sound: Sound) -> &'static str {
    match sound {
        Sound::Deafen => "settings.sounds.deafen",
        Sound::Undeafen => "settings.sounds.undeafen",
        Sound::Mute => "settings.sounds.mute",
        Sound::Unmute => "settings.sounds.unmute",
        Sound::Join => "settings.sounds.user_join",
        Sound::Leave => "settings.sounds.user_leave",
        Sound::StreamStart => "settings.sounds.stream_started",
        Sound::StreamStop => "settings.sounds.stream_stopped",
        Sound::ViewerJoin => "settings.sounds.viewer_join",
        Sound::ViewerLeave => "settings.sounds.viewer_leave",
        Sound::Message | Sound::Mention => "settings.sounds.new_message",
    }
}

fn row(ui: Ui<'_>, sound: Sound) -> AnyElement {
    let session = ui.handle.session();
    let on = !session
        .read(ui.cx)
        .layout()
        .voice
        .disabled_sounds
        .contains(&sound);
    let id = ElementId::Name(SharedString::from(format!("sound-toggle-{sound:?}")));
    let preview_id = SharedString::from(format!("sound-preview-{sound:?}"));
    let preview = move |_: &ClickEvent, _: &mut Window, _: &mut App| {
        sounds::play(Default::default(), sound, 1.0, None);
    };
    Toggle::new(tr(name_key(sound)), on)
        .under(link(
            ui,
            preview_id,
            tr("settings.sounds.preview_sound"),
            preview,
        ))
        .row(
            ui,
            id,
            Some(ui.handle.modify(move |layout, root, _| {
                if layout.voice.disabled_sounds.contains(&sound) {
                    layout.voice.disabled_sounds.remove(&sound);
                } else {
                    layout.voice.disabled_sounds.insert(sound);
                }
                selixyyap_layout::store(root, "disabled_sounds", &layout.voice.disabled_sounds);
            })),
        )
}

fn fold(ui: Ui<'_>, hidden: &[(Sound, &str)]) -> AnyElement {
    let open = ui.screen.sounds_open;
    let label = if open {
        tr("settings.sounds.show_fewer").to_owned()
    } else {
        fill(tr("settings.sounds.show_more"), &[&hidden.len()])
    };
    let names: Vec<&str> = hidden
        .iter()
        .take(FOLD_NAMES)
        .map(|(sound, _)| tr(name_key(*sound)))
        .collect();
    let summary = fill(tr("settings.sounds.more_summary"), &[&names.join(", ")]);
    let button = IconButton::new("sounds-fold", Icon::ChevronDown)
        .size(ButtonSize::Lg)
        .on_click(
            ui.handle
                .act(|screen, _, _| screen.sounds_open = !screen.sounds_open),
        );
    setting_row(
        ui,
        label,
        (!open)
            .then(|| note(ui, summary).into_any_element())
            .into_iter()
            .collect(),
        Some(button.into_any_element()),
    )
}

pub(crate) fn voice_sounds(ui: Ui<'_>) -> Vec<AnyElement> {
    let (first, rest) = SOUNDS.split_at(SOUNDS_SHOWN.min(SOUNDS.len()));
    let mut rows: Vec<AnyElement> = first.iter().map(|(sound, _)| row(ui, *sound)).collect();
    if rest.is_empty() {
        return vec![divided(rows)];
    }
    if ui.screen.sounds_open {
        rows.extend(rest.iter().map(|(sound, _)| row(ui, *sound)));
    }
    rows.push(fold(ui, rest));
    vec![divided(rows)]
}
