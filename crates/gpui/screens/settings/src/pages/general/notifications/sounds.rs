use gpui::{AnyElement, App, ClickEvent, SharedString, Window};
use selixyyap_core::{
    i18n::tr,
    sounds::{self, Sound},
};
use selixyyap_layout::Layout;

use crate::{
    common::{Toggle, Ui, divided, link, related_block},
    pages::Section,
};

struct Row {
    id: &'static str,
    label: &'static str,
    sound: Option<Sound>,
    key: &'static str,
    read: fn(&Layout) -> bool,
    flip: fn(&mut Layout),
}

const ROWS: [Row; 3] = [
    Row {
        id: "toggle-msg-sound",
        label: "settings.sounds.new_message",
        sound: Some(Sound::Message),
        key: "message_sound",
        read: |layout| layout.prefs.message_sound.unwrap_or(true),
        flip: |layout| {
            layout.prefs.message_sound = Some(!layout.prefs.message_sound.unwrap_or(true));
        },
    },
    Row {
        id: "toggle-selected-channel-sound",
        label: "settings.sounds.new_message_in_the_channel_i_m_currently",
        sound: Some(Sound::Message),
        key: "notify_selected_channel",
        read: |layout| layout.prefs.notify_selected_channel,
        flip: |layout| {
            layout.prefs.notify_selected_channel = !layout.prefs.notify_selected_channel;
        },
    },
    Row {
        id: "toggle-ring-sound",
        label: "settings.sounds.incoming_ring",
        sound: None,
        key: "ring_sound",
        read: |layout| layout.prefs.ring_sound.unwrap_or(true),
        flip: |layout| {
            layout.prefs.ring_sound = Some(!layout.prefs.ring_sound.unwrap_or(true));
        },
    },
];

fn sound_row(ui: Ui<'_>, row: &Row, silenced: bool) -> AnyElement {
    let session = ui.handle.session();
    let on = (row.read)(session.read(ui.cx).layout());
    let flip = row.flip;
    let mut toggle = Toggle::new(tr(row.label), on && !silenced);
    if let Some(sound) = row.sound {
        let preview = move |_: &ClickEvent, _: &mut Window, _: &mut App| {
            sounds::play(Default::default(), sound, 1.0, None);
        };
        let words = tr("settings.sounds.preview_sound");
        toggle = toggle.under(link(
            ui,
            SharedString::from(format!("{}-preview", row.id)),
            words,
            preview,
        ));
    }
    toggle.row(
        ui,
        row.id,
        (!silenced).then(|| ui.handle.store(row.key, !on, move |layout, _| flip(layout))),
    )
}

fn voice_related(ui: Ui<'_>) -> AnyElement {
    related_block(
        ui,
        "sounds-related-voice",
        (
            Section::VoiceVideo.icon(),
            Section::VoiceVideo.title().into(),
            tr("settings.sounds.related_voice").into(),
        ),
        ui.handle
            .act(|screen, _, cx| screen.select(Section::VoiceVideo, cx)),
    )
}

pub(crate) fn notification_sounds(ui: Ui<'_>) -> Vec<AnyElement> {
    let session = ui.handle.session();
    let silenced = session.read(ui.cx).layout().prefs.disable_all_sounds;
    let mut rows: Vec<AnyElement> = ROWS
        .iter()
        .map(|row| sound_row(ui, row, silenced))
        .collect();
    rows.push(
        Toggle::new(
            tr("settings.sounds.disable_all_notification_sounds"),
            silenced,
        )
        .about(tr(
            "settings.sounds.disables_all_notification_sounds_includi",
        ))
        .row(
            ui,
            "toggle-disable-all-sounds",
            Some(
                ui.handle
                    .store("disable_all_sounds", !silenced, |layout, _| {
                        layout.prefs.disable_all_sounds = !layout.prefs.disable_all_sounds;
                    }),
            ),
        ),
    );
    vec![divided(rows), voice_related(ui)]
}
